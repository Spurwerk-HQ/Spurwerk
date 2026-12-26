// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The design tokens (design system 02), each with a typed name.

/// The name of a value that every theme can set.
pub(crate) trait Token: Copy + Ord + Sized + 'static {
    /// Every token of the kind.
    const ALL: &'static [Self];

    /// The name as theme files write it.
    fn name(self) -> &'static str;

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|token| token.name() == name)
    }
}

/// Declares the tokens of one kind and a record with one value for each of them.
macro_rules! tokens {
    (
        $(#[$meta:meta])*
        $token:ident, $values:ident {
            $($(#[$doc:meta])* $variant:ident $field:ident = $name:literal,)+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[non_exhaustive]
        pub enum $token {
            $($(#[$doc])* $variant,)+
        }

        impl $token {
            /// Every token of this kind, in the order of the design system.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            /// The name as theme files write it.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }
        }

        impl Token for $token {
            const ALL: &'static [Self] = Self::ALL;

            fn name(self) -> &'static str {
                self.name()
            }
        }

        /// One value for each token of the kind.
        #[derive(Clone, Debug, PartialEq)]
        pub(crate) struct $values<V> {
            $($field: V,)+
        }

        impl<V: Copy> $values<V> {
            pub(crate) fn try_from_fn<E>(
                mut value: impl FnMut($token) -> Result<V, E>,
            ) -> Result<Self, E> {
                Ok(Self {
                    $($field: value($token::$variant)?,)+
                })
            }

            pub(crate) fn get(&self, token: $token) -> V {
                match token {
                    $($token::$variant => self.$field,)+
                }
            }
        }
    };
}

tokens! {
    /// A colour role (design system 03).
    ColourToken, Colours {
        /// The frame of the window.
        SurfaceWindow surface_window = "surface.window",
        /// Docked panels.
        SurfacePanel surface_panel = "surface.panel",
        /// Menus, popovers and tooltips.
        SurfaceRaised surface_raised = "surface.raised",
        /// The inside of input fields.
        SurfaceSunken surface_sunken = "surface.sunken",
        /// A control or row under the pointer.
        SurfaceHover surface_hover = "surface.hover",
        /// A control or row being pressed.
        SurfacePressed surface_pressed = "surface.pressed",
        /// Separators without a meaning.
        BorderHairline border_hairline = "border.hairline",
        /// The outline of a control.
        BorderControl border_control = "border.control",
        /// The outline of what is under the pointer or pressed, where fills do not show it.
        BorderHover border_hover = "border.hover",
        /// Content and labels.
        TextPrimary text_primary = "text.primary",
        /// Supporting text.
        TextSecondary text_secondary = "text.secondary",
        /// Labels of unavailable controls.
        TextDisabled text_disabled = "text.disabled",
        /// Links, always underlined.
        TextLink text_link = "text.link",
        /// The primary action and the active tool.
        AccentFill accent_fill = "accent.fill",
        /// Text and symbols on the accent.
        AccentOnFill accent_on_fill = "accent.on-fill",
        /// Lines in the accent colour.
        AccentEdge accent_edge = "accent.edge",
        /// Selected rows and items.
        SelectionFill selection_fill = "selection.fill",
        /// Text and symbols on a selection.
        SelectionOnFill selection_on_fill = "selection.on-fill",
        /// The bar beside a selected row.
        SelectionIndicator selection_indicator = "selection.indicator",
        /// The outer tone of the focus indicator.
        FocusRing focus_ring = "focus.ring",
        /// The inner tone of the focus indicator.
        FocusInner focus_inner = "focus.inner",
        /// Symbols and bars of an error.
        StatusError status_error = "status.error",
        /// Words of an error.
        StatusErrorText status_error_text = "status.error-text",
        /// Symbols and bars of a warning.
        StatusWarning status_warning = "status.warning",
        /// Words of a warning.
        StatusWarningText status_warning_text = "status.warning-text",
        /// Symbols and bars of a success.
        StatusSuccess status_success = "status.success",
        /// Words of a success.
        StatusSuccessText status_success_text = "status.success-text",
        /// The emergency-stop control.
        SafetyStopFill safety_stop_fill = "safety.stop-fill",
        /// The label of the emergency-stop control.
        SafetyStopOnFill safety_stop_on_fill = "safety.stop-on-fill",
        /// The ground of the plan canvas and the control panel.
        CanvasBackground canvas_background = "canvas.background",
        /// Fine lines of the grid.
        CanvasGridMinor canvas_grid_minor = "canvas.grid-minor",
        /// Coarse lines of the grid.
        CanvasGridMajor canvas_grid_major = "canvas.grid-major",
        /// The first polarity.
        CanvasPolarityA canvas_polarity_a = "canvas.polarity-a",
        /// The second polarity, always dashed.
        CanvasPolarityB canvas_polarity_b = "canvas.polarity-b",
        /// Free track.
        ControlPanelTrackFree control_panel_track_free = "control-panel.track-free",
        /// A set route.
        ControlPanelRoute control_panel_route = "control-panel.route",
        /// Occupied track.
        ControlPanelOccupied control_panel_occupied = "control-panel.occupied",
        /// Track whose state is not known.
        ControlPanelUnknown control_panel_unknown = "control-panel.unknown",
        /// Track with a short circuit.
        ControlPanelShortCircuit control_panel_short_circuit = "control-panel.short-circuit",
        /// The lamp of a signal at stop.
        ControlPanelSignalStop control_panel_signal_stop = "control-panel.signal-stop",
        /// The lamp of a signal at proceed.
        ControlPanelSignalProceed control_panel_signal_proceed = "control-panel.signal-proceed",
        /// The lamp of a signal at caution.
        ControlPanelSignalCaution control_panel_signal_caution = "control-panel.signal-caution",
        /// The background of the 3D view.
        SceneBackground scene_background = "scene.background",
        /// The ground of the 3D view.
        SceneGround scene_ground = "scene.ground",
        /// The grid of the 3D view.
        SceneGrid scene_grid = "scene.grid",
        /// A button at rest.
        ButtonFillRest button_fill_rest = "component.button.fill-rest",
        /// A button under the pointer.
        ButtonFillHover button_fill_hover = "component.button.fill-hover",
        /// A button being pressed.
        ButtonFillPressed button_fill_pressed = "component.button.fill-pressed",
        /// The outline of a button.
        ButtonBorderRest button_border_rest = "component.button.border-rest",
        /// The outline of an unavailable button.
        ButtonBorderDisabled button_border_disabled = "component.button.border-disabled",
        /// The label of a button.
        ButtonLabelRest button_label_rest = "component.button.label-rest",
        /// The label of an unavailable button.
        ButtonLabelDisabled button_label_disabled = "component.button.label-disabled",
        /// The primary button.
        ButtonPrimaryFillRest button_primary_fill_rest = "component.button.primary-fill-rest",
        /// The label of the primary button.
        ButtonPrimaryLabelRest button_primary_label_rest = "component.button.primary-label-rest",
        /// The outline of the primary button.
        ButtonPrimaryBorderRest button_primary_border_rest = "component.button.primary-border-rest",
        /// The outline of the primary button under the pointer.
        ButtonPrimaryBorderHover button_primary_border_hover = "component.button.primary-border-hover",
        /// The label of a destructive button.
        ButtonDestructiveLabelRest button_destructive_label_rest = "component.button.destructive-label-rest",
        /// The outline of a destructive button.
        ButtonDestructiveBorderRest button_destructive_border_rest = "component.button.destructive-border-rest",
        /// A menu and the list of a drop-down.
        MenuFill menu_fill = "component.menu.fill",
        /// The outline of a menu.
        MenuBorder menu_border = "component.menu.border",
        /// A menu item under the pointer.
        MenuItemFillHover menu_item_fill_hover = "component.menu.item-fill-hover",
        /// The shortcut beside a menu item.
        MenuShortcut menu_shortcut = "component.menu.shortcut",
        /// The inside of a field.
        FieldFillRest field_fill_rest = "component.field.fill-rest",
        /// The outline of a field.
        FieldBorderRest field_border_rest = "component.field.border-rest",
        /// The outline of a field under the pointer.
        FieldBorderHover field_border_hover = "component.field.border-hover",
        /// The outline of a field with a wrong value.
        FieldBorderError field_border_error = "component.field.border-error",
        /// The value of a field.
        FieldText field_text = "component.field.text",
        /// The hint below a field.
        FieldHint field_hint = "component.field.hint",
        /// The unit behind a value in a field.
        FieldUnit field_unit = "component.field.unit",
        /// The outline of a check box.
        CheckBoxRest check_box_rest = "component.check.box-rest",
        /// The inside of a check box that is on.
        CheckFillChecked check_fill_checked = "component.check.fill-checked",
        /// The mark in a check box that is on.
        CheckMark check_mark = "component.check.mark",
        /// The inside of a toggle button that is on.
        ToggleFillOn toggle_fill_on = "component.toggle.fill-on",
        /// The label of a toggle button that is on.
        ToggleLabelOn toggle_label_on = "component.toggle.label-on",
        /// The outline and the bar of a toggle button that is on.
        ToggleBorderOn toggle_border_on = "component.toggle.border-on",
        /// The circle of an option.
        RadioCircleRest radio_circle_rest = "component.radio.circle-rest",
        /// The dot in the circle of the selected option.
        RadioDot radio_dot = "component.radio.dot",
        /// The part of a slider that is not filled.
        SliderTrack slider_track = "component.slider.track",
        /// The filled part of a slider.
        SliderFill slider_fill = "component.slider.fill",
        /// The thumb of a slider.
        SliderThumb slider_thumb = "component.slider.thumb",
        /// The outline of a slider.
        SliderBorder slider_border = "component.slider.border",
        /// The part of a progress bar that is still to do.
        ProgressTrack progress_track = "component.progress.track",
        /// The part of a progress bar that is done.
        ProgressFill progress_fill = "component.progress.fill",
        /// The outline of a progress bar.
        ProgressBorder progress_border = "component.progress.border",
        /// The label of a tab.
        TabLabelRest tab_label_rest = "component.tab.label-rest",
        /// The label of the selected tab.
        TabLabelSelected tab_label_selected = "component.tab.label-selected",
        /// The bar of the selected tab.
        TabBarSelected tab_bar_selected = "component.tab.bar-selected",
        /// A dialog.
        DialogFill dialog_fill = "component.dialog.fill",
        /// The outline of a dialog.
        DialogBorder dialog_border = "component.dialog.border",
        /// A toast.
        ToastFill toast_fill = "component.toast.fill",
        /// The outline of a toast.
        ToastBorder toast_border = "component.toast.border",
        /// The text of a toast.
        ToastText toast_text = "component.toast.text",
        /// A docked panel.
        PanelFill panel_fill = "component.panel.fill",
        /// The header of a docked panel.
        PanelHeaderFill panel_header_fill = "component.panel.header-fill",
        /// The line between two docked panels.
        PanelSeparator panel_separator = "component.panel.separator",
        /// The row of a table below the pointer.
        TableRowHover table_row_hover = "component.table.row-hover",
        /// A selected row of a table.
        TableRowSelected table_row_selected = "component.table.row-selected",
        /// Text in a selected row of a table.
        TableTextSelected table_text_selected = "component.table.text-selected",
        /// The bar at the start of a selected row of a table.
        TableIndicator table_indicator = "component.table.indicator",
        /// The titles of the columns of a table.
        TableHeader table_header = "component.table.header",
        /// The track-power control at rest.
        TrackPowerFillRest track_power_fill_rest = "component.track-power.fill-rest",
        /// The track-power control under the pointer.
        TrackPowerFillHover track_power_fill_hover = "component.track-power.fill-hover",
        /// The track-power control being pressed.
        TrackPowerFillPressed track_power_fill_pressed = "component.track-power.fill-pressed",
        /// The outline of the track-power control.
        TrackPowerBorderRest track_power_border_rest = "component.track-power.border-rest",
        /// The label of the track-power control.
        TrackPowerLabelRest track_power_label_rest = "component.track-power.label-rest",
        /// The symbol of the track-power control while power is on.
        TrackPowerSymbolOn track_power_symbol_on = "component.track-power.symbol-on",
        /// The symbols of the track-power control while power is off or not certain.
        TrackPowerSymbolOff track_power_symbol_off = "component.track-power.symbol-off",
    }
}

tokens! {
    /// A length (design system 05 and 09 §2).
    LengthToken, Lengths {
        /// Between an icon and its label.
        Space1 space_1 = "space.1",
        /// Between related controls.
        Space2 space_2 = "space.2",
        /// Padding of panels and popovers.
        Space3 space_3 = "space.3",
        /// Between groups.
        Space4 space_4 = "space.4",
        /// Padding of dialogs.
        Space6 space_6 = "space.6",
        /// Between major regions of a page.
        Space8 space_8 = "space.8",
        /// Height of a control.
        SizeControl size_control = "size.control",
        /// Height of a dense table row.
        SizeRowDense size_row_dense = "size.row-dense",
        /// Smallest pointer target.
        SizeTargetMin size_target_min = "size.target-min",
        /// Target for use by touch.
        SizeTouchTarget size_touch_target = "size.touch-target",
        /// Smallest side of a safety control.
        SizeSafetyMin size_safety_min = "size.safety-min",
        /// A cell of the control-panel grid.
        SizePanelCell size_panel_cell = "size.panel-cell",
        /// A selection handle on a canvas.
        SizeHandle size_handle = "size.handle",
        /// Icons in menus and dense rows.
        SizeIconSmall size_icon_small = "size.icon-small",
        /// Icons in toolbars, buttons and tabs.
        SizeIcon size_icon = "size.icon",
        /// Icons of the safety controls and empty states.
        SizeIconLarge size_icon_large = "size.icon-large",
        /// Corners of controls.
        RadiusControl radius_control = "radius.control",
        /// Corners of panels, tables, menus and the selection.
        RadiusNone radius_none = "radius.none",
        /// Separators.
        StrokeHairline stroke_hairline = "stroke.hairline",
        /// The outline of a control.
        StrokeControl stroke_control = "stroke.control",
        /// The outline of what is under the pointer or pressed; none where fills show it.
        StrokeHover stroke_hover = "stroke.hover",
        /// The focus ring.
        StrokeFocus stroke_focus = "stroke.focus",
        /// The bar beside a selected row.
        StrokeSelectionIndicator stroke_selection_indicator = "stroke.selection-indicator",
        /// Borders of transient surfaces under high contrast.
        StrokeContrastBorder stroke_contrast_border = "stroke.contrast-border",
        /// The stroke of every icon.
        StrokeIcon stroke_icon = "stroke.icon",
    }
}

tokens! {
    /// A text style (design system 04 §3).
    TextToken, TextStyles {
        /// Supporting text, status bar and hints.
        Caption caption = "type.caption",
        /// Column headers and small group labels.
        CaptionStrong caption_strong = "type.caption-strong",
        /// Controls, lists and messages.
        Body body = "type.body",
        /// Group headings and emphasis.
        BodyStrong body_strong = "type.body-strong",
        /// Section headings.
        Subtitle subtitle = "type.subtitle",
        /// Titles of windows, dialogs and pages.
        Title title = "type.title",
        /// Numbers beside body text.
        Number number = "type.number",
        /// Numbers beside captions.
        NumberCaption number_caption = "type.number-caption",
        /// Labels of the safety controls.
        Safety safety = "type.safety",
        /// The speed readout of a throttle.
        Speed speed = "type.speed",
    }
}

tokens! {
    /// A line pattern (design system 05 §4).
    PatternToken, Patterns {
        /// Shunting routes and the second polarity.
        Dash dash = "pattern.dash",
        /// The unknown state on the control panel, with round caps.
        Dot dot = "pattern.dot",
    }
}

tokens! {
    /// A duration (design system 06 §1).
    DurationToken, Durations {
        /// Everything that does not move.
        MotionInstant motion_instant = "motion.instant",
        /// Small feedback.
        MotionFast motion_fast = "motion.fast",
        /// A panel or popover opening or closing.
        MotionNormal motion_normal = "motion.normal",
        /// A canvas view moving to a new position.
        MotionSlow motion_slow = "motion.slow",
        /// Before a tooltip shows on hover.
        DelayTooltip delay_tooltip = "delay.tooltip",
        /// How long a toast stays.
        DelayToast delay_toast = "delay.toast",
    }
}

tokens! {
    /// The curve of a motion (design system 06 §1).
    EasingToken, Easings {
        /// Elements arriving.
        Enter enter = "easing.enter",
        /// Elements leaving.
        Exit exit = "easing.exit",
        /// Elements moving from one place to another.
        Move move_between = "easing.move",
    }
}
