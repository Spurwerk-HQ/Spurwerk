// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

using System;
using System.IO;
using System.Text;
using System.Windows.Automation;

/// <summary>Reads what the spike window exposes through UI Automation: the tree and its events.</summary>
public static class UiaSpike
{
    /// <summary>Finds the top-level window with this title, waiting up to ten seconds.</summary>
    public static AutomationElement FindWindow(string title)
    {
        var condition = new PropertyCondition(AutomationElement.NameProperty, title);
        for (int i = 0; i < 50; i++)
        {
            var window = AutomationElement.RootElement.FindFirst(TreeScope.Children, condition);
            if (window != null) return window;
            System.Threading.Tasks.Task.Delay(200).Wait();
        }
        return null;
    }

    /// <summary>The raw-view tree below the window, one element per line.</summary>
    public static string Dump(AutomationElement window)
    {
        var sb = new StringBuilder();
        Walk(TreeWalker.RawViewWalker, window, 0, sb);
        return sb.ToString();
    }

    static void Walk(TreeWalker walker, AutomationElement element, int depth, StringBuilder sb)
    {
        if (depth > 40) return;
        sb.Append(' ', depth * 2).AppendLine(Describe(element));
        var child = walker.GetFirstChild(element);
        while (child != null)
        {
            Walk(walker, child, depth + 1, sb);
            child = walker.GetNextSibling(child);
        }
    }

    /// <summary>Control type, name and the states a screen reader reads from one element.</summary>
    public static string Describe(AutomationElement e)
    {
        var sb = new StringBuilder();
        // Each part is read on its own, so that one property the client cannot convert names itself.
        void Add(string what, Func<string> read)
        {
            try { sb.Append(read()); }
            catch (Exception ex) { sb.Append(" !").Append(what).Append(':').Append(ex.GetType().Name); }
        }
        string Prop(AutomationProperty property)
        {
            var v = e.GetCurrentPropertyValue(property, true);
            return v == null || v == AutomationElement.NotSupported ? null : v.ToString();
        }
        string Pattern<T>(AutomationPattern pattern, Func<T, string> read) where T : BasePattern
        {
            return e.TryGetCurrentPattern(pattern, out object p) ? read((T)p) : "";
        }
        Add("type", () => e.GetCurrentPropertyValue(AutomationElement.ControlTypeProperty, true) is ControlType t
            ? t.ProgrammaticName.Replace("ControlType.", "") : "?");
        Add("name", () => " \"" + Prop(AutomationElement.NameProperty) + "\"");
        Add("lct", () => Prop(AutomationElement.LocalizedControlTypeProperty) is string s && s.Length > 0 ? " lct=" + s : "");
        Add("focusable", () => Prop(AutomationElement.IsKeyboardFocusableProperty) == "True" ? " focusable" : "");
        Add("focused", () => Prop(AutomationElement.HasKeyboardFocusProperty) == "True" ? " FOCUSED" : "");
        Add("enabled", () => Prop(AutomationElement.IsEnabledProperty) == "False" ? " disabled" : "");
        Add("offscreen", () => Prop(AutomationElement.IsOffscreenProperty) == "True" ? " offscreen" : "");
        Add("help", () => Prop(AutomationElement.HelpTextProperty) is string s && s.Length > 0 ? " help=\"" + s + "\"" : "");
        Add("labelledby", () => e.GetCurrentPropertyValue(AutomationElement.LabeledByProperty, true) is AutomationElement l
            ? " labelledby=\"" + l.Current.Name + "\"" : "");
        Add("selected", () => Pattern<SelectionItemPattern>(SelectionItemPattern.Pattern, p => p.Current.IsSelected ? " selected" : " unselected"));
        Add("toggle", () => Pattern<TogglePattern>(TogglePattern.Pattern, p => " toggle=" + p.Current.ToggleState));
        Add("value", () => Pattern<ValuePattern>(ValuePattern.Pattern, p => " value=\"" + p.Current.Value + "\""));
        Add("range", () => Pattern<RangeValuePattern>(RangeValuePattern.Pattern,
            p => " range=" + p.Current.Value + " [" + p.Current.Minimum + ".." + p.Current.Maximum + "]"));
        Add("expand", () => Pattern<ExpandCollapsePattern>(ExpandCollapsePattern.Pattern, p => " expand=" + p.Current.ExpandCollapseState));
        Add("invoke", () => Pattern<InvokePattern>(InvokePattern.Pattern, _ => " invoke"));
        Add("selection", () => Pattern<SelectionPattern>(SelectionPattern.Pattern, _ => " selection-container"));
        Add("text", () => Pattern<TextPattern>(TextPattern.Pattern, _ => " text"));
        Add("grid", () => Pattern<GridPattern>(GridPattern.Pattern, p => " grid=" + p.Current.RowCount + "x" + p.Current.ColumnCount));
        Add("table", () => Pattern<TablePattern>(TablePattern.Pattern, _ => " table"));
        Add("scroll", () => Pattern<ScrollPattern>(ScrollPattern.Pattern, _ => " scroll"));
        Add("window", () => Pattern<WindowPattern>(WindowPattern.Pattern, p => p.Current.IsModal ? " modal" : " window"));
        return sb.ToString();
    }

    /// <summary>Lines recorded by <see cref="Record"/>, in order, safe to add to from any thread.</summary>
    public sealed class Recorder
    {
        readonly System.Collections.ArrayList lines = System.Collections.ArrayList.Synchronized(new System.Collections.ArrayList());
        readonly DateTime start = DateTime.Now;

        /// <summary>Adds a line with the time since the start.</summary>
        public void Add(string text) => lines.Add($"{(DateTime.Now - start).TotalMilliseconds,9:F0} ms  {text}");

        /// <summary>The lines so far.</summary>
        public string[] Lines => (string[])lines.ToArray(typeof(string));
    }

    /// <summary>
    /// Records focus events of the process and live-region events of the windows until all
    /// handlers are removed.
    /// </summary>
    public static Recorder Record(int pid, AutomationElement[] windows)
    {
        var recorder = new Recorder();
        Automation.AddAutomationFocusChangedEventHandler((s, _) =>
        {
            if (s is AutomationElement el && el.Current.ProcessId == pid) recorder.Add("focus: " + Describe(el));
        });
        foreach (var window in windows)
        {
            string name = window.Current.Name;
            Automation.AddAutomationEventHandler(AutomationElementIdentifiers.LiveRegionChangedEvent, window,
                TreeScope.Subtree, (s, _) =>
                {
                    if (s is AutomationElement el) recorder.Add($"live region changed in \"{name}\": " + Describe(el));
                });
        }
        return recorder;
    }
}
