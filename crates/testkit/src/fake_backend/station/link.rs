// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How a command station in memory loses its connection and takes it up again.

use spwk_hal::api::AlarmKind;
use spwk_hal::api::CONNECTION_LIMIT;
use spwk_hal::api::LinkState;
use spwk_hal::api::Report;
use spwk_shared_kernel::api::Timestamp;

use crate::fake_backend::Answers;
use crate::fake_backend::station::Station;
use crate::fake_backend::station::Ways;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cable {
    Plugged,
    Cut,
}

/// The connection as the backend sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Link {
    Up,
    /// It answers again, and the emergency stop has yet to learn it. Nothing passes until then.
    Returning,
    Lost,
}

impl Station {
    /// Asks the command station for a sign of life, as a backend does whose peer has nothing to
    /// say, and notices when it has been silent for too long and when it answers again.
    pub(in crate::fake_backend) fn poll(&mut self) {
        if self.is_answering() {
            self.hear();
        } else {
            self.expire();
        }
    }

    pub(super) fn is_answering(&self) -> bool {
        self.cable == Cable::Plugged && self.answers != Answers::Never
    }

    /// Notes that it answered. An answer that comes too late does not hide that the connection was
    /// lost.
    pub(super) fn hear(&mut self) {
        self.expire();
        if let Some(ways) = &self.ways {
            ways.heard_at.replace(Some(ways.clock.now()));
        }
        self.regain();
    }

    /// When it last answered, or when the connection was made.
    pub(in crate::fake_backend) fn answered_at(&self) -> Timestamp {
        let answered_at = |ways: &Ways| ways.heard_at.get();
        self.ways.as_ref().and_then(answered_at).unwrap_or_default()
    }

    /// Gives the connection up if the command station has been silent for too long.
    pub(super) fn expire(&mut self) {
        let answered_at = self.answered_at();
        let silence = |ways: &Ways| ways.clock.now().since(answered_at);
        if self.ways.as_ref().map(silence) >= Some(CONNECTION_LIMIT) {
            self.lose();
        }
    }

    /// Cuts the cable, which the backend notices at once.
    pub(in crate::fake_backend) fn cut(&mut self) {
        self.lose();
        self.cable = Cable::Cut;
    }

    pub(in crate::fake_backend) fn plug_in(&mut self) {
        self.cable = Cable::Plugged;
        self.poll();
    }

    /// The backend gives the connection up; nothing that waits goes out any more.
    fn lose(&mut self) {
        if self.link == Link::Lost {
            return;
        }
        self.link = Link::Lost;
        self.void_tickets();
        let track_power = self.reported_power.take();
        self.raise(AlarmKind::ConnectionLost { track_power });
        self.report_link();
    }

    /// The backend takes the connection up again.
    fn regain(&mut self) {
        if self.link == Link::Lost {
            self.link = Link::Returning;
            self.raise(AlarmKind::ConnectionReturned);
        }
    }

    /// Opens a connection that returned once the emergency stop has heard every alarm.
    pub(in crate::fake_backend) fn open(&mut self) {
        if self.link == Link::Returning && self.post.alarms.is_empty() {
            self.link = Link::Up;
            self.void_tickets();
            self.report_link();
        }
    }

    fn void_tickets(&self) {
        if let Some(ways) = &self.ways {
            ways.gate.void_tickets();
        }
    }

    /// Tells whether the command station answers, which the backend itself knows.
    pub(in crate::fake_backend) fn report_link(&mut self) {
        let link = match self.link {
            Link::Up => LinkState::Up,
            Link::Returning | Link::Lost => LinkState::Lost,
        };
        self.tell(Report::Link(link));
    }
}
