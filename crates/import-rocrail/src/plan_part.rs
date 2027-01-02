// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the elements of a plan stand for.

use spwk_ports_interchange::api::UnusedPart;

/// What an element stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlanPart {
    /// A locomotive or a car.
    Vehicle,
    /// Something that Spurwerk has no place for yet.
    Unused(UnusedPart),
    /// A list of other parts, or a detail of the part that holds it.
    Detail,
    /// Nothing that is known.
    Unknown,
}

impl PlanPart {
    pub(crate) fn of(element: &str) -> Self {
        let unused = match element {
            "lc" | "car" => return Self::Vehicle,
            "tk" | "tx" | "zlevel" => UnusedPart::Panel,
            "bk" | "sb" | "seltab" | "link" | "location" => UnusedPart::Blocks,
            "sw" | "tt" => UnusedPart::Turnouts,
            "sg" => UnusedPart::Signals,
            "fb" | "mv" => UnusedPart::Sensors,
            "co" | "accgroup" | "light" | "weather" => UnusedPart::Outputs,
            "st" => UnusedPart::Routes,
            "sc" | "tour" | "waybill" => UnusedPart::Schedules,
            "ac" | "actionctrl" | "vr" => UnusedPart::Actions,
            "digint" | "booster" | "dec" => UnusedPart::Devices,
            "module" => UnusedPart::Modules,
            "operator" => UnusedPart::Trains,
            "fundef" => UnusedPart::Functions,
            "cvbyte" => UnusedPart::DecoderValues,
            _ if is_detail(element) => return Self::Detail,
            _ => return Self::Unknown,
        };
        Self::Unused(unused)
    }
}

/// Whether the element is a list, a detail of a part or a remark.
#[rustfmt::skip]
fn is_detail(element: &str) -> bool {
    element.ends_with("list") || matches!(
        element,
        "plan" | "modplan" | "remark" | "system" | "competition" | "wio" | "lightctrl"
        // Of the panel, the routes and the timetables.
        | "accessoryctrl" | "actioncond" | "color" | "connection" | "ctc" | "excl" | "fbevent"
        | "fbstatistic" | "incl" | "itemres" | "linkcond" | "night" | "noon" | "scentry" | "section"
        | "seltabpos" | "speedcondition" | "stcondition" | "sunrise" | "sunset" | "swcmd"
        | "tourentry" | "track" | "weathercolor" | "weathertheme"
        // Of vehicles.
        | "adip" | "bat" | "bbt" | "bkopt" | "dipgroup" | "dipvalue" | "mtn" | "sbt"
        // Of command stations, boosters and accessory decoders.
        | "bidib" | "bidibnode" | "boosterevent" | "cbnode" | "cbnodeevent" | "cbnodevar"
        | "channelsetup" | "dcc232" | "dccpp" | "dmx" | "hsi88" | "hue" | "links88" | "loconet"
        | "locosetup" | "macro" | "macroline" | "mbus" | "modbus" | "modbusdev" | "opendcc"
        | "options" | "portsetup" | "rcan" | "rocnet" | "rocnetnode" | "rocnetnodeoptions"
        | "roller" | "slotserver" | "spl" | "srcp" | "upnp" | "upnpnode" | "upnpservice"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements_are_told_apart() {
        assert_eq!(PlanPart::of("lc"), PlanPart::Vehicle);
        assert_eq!(PlanPart::of("sw"), PlanPart::Unused(UnusedPart::Turnouts));
        assert_eq!(PlanPart::of("swlist"), PlanPart::Detail);
        assert_eq!(PlanPart::of("swcmd"), PlanPart::Detail);
        assert_eq!(PlanPart::of("dragon"), PlanPart::Unknown);
    }
}
