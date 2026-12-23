// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Example importer for `WinTrack` plan files (`.tra`), a spike for R-IO-8a.
//!
//! [`Plan::parse`] reads a file without losing a byte: what is not understood stays in the model as
//! undecoded bytes. [`Layout::from_plan`] turns the plan into layers, track pieces with endpoints
//! and joints, drawings and placed library objects, and lists everything it could not resolve.
//!
//! The format knowledge comes only from plan files, never from the program that writes them. Lengths
//! are millimetres, x points right, y points up, and angles are radians, counter-clockwise.

mod article_shapes;
mod cp1252;
mod error;
mod issue;
mod layout;
mod parser;
mod plan;
mod pose;
mod reader;
mod shape;
mod svg;

pub use article_shapes::ArticleShapes;
pub use error::ParseError;
pub use issue::Issue;
pub use layout::{
    Article, ArticleNumber, Content, Endpoint, EndpointRef, EndpointSource, Item, Layout,
};
pub use plan::{
    ArticleId, Definition, LAYER_COUNT, Layer, ObjectNumber, PlacedObject, Plan, Preview,
};
pub use pose::Pose;
pub use shape::{PolylineStep, Shape, UnsupportedDrawing};
pub use svg::render as render_svg;
