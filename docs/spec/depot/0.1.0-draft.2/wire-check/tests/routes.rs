// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check the draft's operation-specific bodies against the three embedded documents.

use serde_json::{Value, json};

const DEVICE: &str = "/v0/oauth/device";
const TOKEN: &str = "/v0/oauth/token";
const REVOKE: &str = "/v0/oauth/revoke";
const RECORDS: &str = "/v0/inventories/{inventory}/records";
const RECORD: &str = "/v0/inventories/{inventory}/records/{record}";
const CHANGES: &str = "/v0/inventories/{inventory}/changes";
const OUTCOME: &str = "/v0/inventories/{inventory}/operations/{operation}";
const FILES: &str = "/v0/inventories/{inventory}/files/{category}";
const UPLOAD: &str = "/v0/inventories/{inventory}/uploads/{upload}";
const FILE: &str = "/v0/inventories/{inventory}/files/{category}/{file}";

const PHOTOS: &[&str] = &["image/jpeg", "image/png", "image/webp", "image/heic"];
const DOCUMENTS: &[&str] = &[
    "application/pdf",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/vnd.oasis.opendocument.text",
    "application/vnd.oasis.opendocument.spreadsheet",
];

#[derive(Clone, Copy)]
enum Body {
    Empty,
    Form(&'static str),
    Authorisation(&'static str),
    Exchange(&'static str),
    Problem,
    Shared(&'static str),
    File,
    Piece,
}

struct Schemas {
    authorisation: Value,
    exchange: Value,
}

impl Schemas {
    #[track_caller]
    fn check(&self, message: &Value, body: Body) {
        assert!(message.is_object());
        let expected = match body {
            Body::Empty => {
                assert!(message.get("content").is_none());
                assert!(message.get("$ref").is_none());
                return;
            }
            Body::Shared(name) => {
                assert_eq!(
                    message,
                    &json!({"$ref": format!("#/components/responses/{name}")})
                );
                return;
            }
            Body::Form(name) => schema(
                &self.authorisation,
                "authorisation",
                "application/x-www-form-urlencoded",
                name,
            ),
            Body::Authorisation(name) => schema(
                &self.authorisation,
                "authorisation",
                "application/json",
                name,
            ),
            Body::Exchange(name) => schema(&self.exchange, "exchange", "application/json", name),
            Body::Problem => schema(
                &self.exchange,
                "exchange",
                "application/problem+json",
                "problem",
            ),
            Body::Piece => json!({"application/partial-upload": {}}),
            Body::File => self.file_content(),
        };
        assert!(message.get("$ref").is_none());
        assert_eq!(message.get("content"), Some(&expected));
    }

    #[track_caller]
    fn file_content(&self) -> Value {
        fn media(rule: &Value) -> &[Value] {
            rule["properties"]["mediaType"]["enum"]
                .as_array()
                .expect("upload media")
        }
        let upload = &self.exchange["$defs"]["upload"];
        let mut content = json!({});
        for item in media(upload) {
            let mime = item.as_str().expect("media type");
            assert!(content.get(mime).is_none());
            content[mime] = json!({});
        }
        assert_eq!(upload["if"]["properties"]["category"]["const"], "photo");
        for (branch, types) in [("then", PHOTOS), ("else", DOCUMENTS)] {
            let actual = media(&upload[branch]);
            assert_eq!(actual.len(), types.len());
            for mime in types {
                assert!(actual.iter().any(|value| value == *mime), "{branch} {mime}");
                assert!(content.get(*mime).is_some(), "{mime}");
            }
        }
        assert_eq!(media(upload).len(), PHOTOS.len() + DOCUMENTS.len());
        content
    }
}

fn schema(document: &Value, file: &str, media: &str, name: &str) -> Value {
    assert!(
        document["$defs"][name].is_object(),
        "{file} definition {name}"
    );
    json!({ (media): { "schema": { "$ref": format!("./{file}.json#/$defs/{name}") } } })
}

struct Routes {
    paths: Value,
    schemas: Schemas,
}

impl Routes {
    fn from_spec() -> Self {
        let mut api: Value = serde_json::from_str(include_str!("../../openapi.json")).unwrap();
        let schemas = Schemas {
            authorisation: serde_json::from_str(include_str!("../../authorisation.json")).unwrap(),
            exchange: serde_json::from_str(include_str!("../../exchange.json")).unwrap(),
        };
        let shared = &api["components"]["responses"];
        schemas.check(
            &shared["authorisationFailure"],
            Body::Authorisation("failure"),
        );
        for name in ["problem", "stale"] {
            schemas.check(&shared[name], Body::Problem);
        }
        assert_eq!(api["security"], json!([{"installation": []}]));
        Self {
            paths: api["paths"].take(),
            schemas,
        }
    }

    #[track_caller]
    fn check(
        &mut self,
        path: &str,
        method: &str,
        name: &str,
        request: Body,
        replies: &[(&str, Body)],
    ) {
        let paths = self.paths.as_object_mut().expect("paths");
        let methods = paths
            .get_mut(path)
            .and_then(Value::as_object_mut)
            .expect("expected route");
        let operation = methods.remove(method).expect("expected method");
        if methods.is_empty() {
            paths.remove(path);
        }
        assert_eq!(operation["operationId"], name);
        if matches!(request, Body::Empty) {
            assert!(operation.get("requestBody").is_none(), "{name}");
        } else {
            let message = &operation["requestBody"];
            assert_eq!(message["required"], true, "{name}");
            self.schemas.check(message, request);
        }
        if matches!(request, Body::Form(_)) {
            assert_eq!(operation["security"], json!([]), "{name}");
        } else {
            assert!(operation.get("security").is_none(), "{name}");
        }
        let responses = operation["responses"].as_object().expect("responses");
        assert_eq!(responses.len(), replies.len(), "{name}");
        for &(status, body) in replies {
            let response = responses
                .get(status)
                .unwrap_or_else(|| panic!("{name} {status}"));
            self.schemas.check(response, body);
        }
    }
}

#[test]
fn every_method_has_its_own_request_and_response_set() {
    use Body::{Authorisation, Empty, Exchange, File, Form, Piece, Problem, Shared};

    let mut routes = Routes::from_spec();
    let failure = ("400", Shared("authorisationFailure"));
    let problem = ("default", Shared("problem"));
    let stale = ("412", Shared("stale"));
    let receipt = ("200", Exchange("receipt"));
    let page = ("200", Exchange("page"));
    let stored = ("201", Exchange("upload"));
    let empty = ("204", Empty);

    routes.check(
        DEVICE,
        "post",
        "requestDeviceCode",
        Form("deviceRequest"),
        &[
            ("200", Authorisation("challenge")),
            failure,
            ("429", Empty),
            ("503", Empty),
        ],
    );
    routes.check(
        TOKEN,
        "post",
        "exchangeDeviceCodeOrRenew",
        Form("tokenRequest"),
        &[("200", Authorisation("issued")), failure],
    );
    routes.check(
        REVOKE,
        "post",
        "revokePairing",
        Form("revoke"),
        &[("200", Empty), failure],
    );

    routes.check(RECORDS, "get", "snapshot", Empty, &[page, problem]);
    routes.check(
        RECORDS,
        "post",
        "create",
        Exchange("create"),
        &[("201", Exchange("receipt")), problem],
    );
    routes.check(
        RECORD,
        "get",
        "preview",
        Empty,
        &[("200", Exchange("record")), problem],
    );
    routes.check(
        RECORD,
        "patch",
        "edit",
        Exchange("edit"),
        &[receipt, stale, problem],
    );
    routes.check(
        RECORD,
        "post",
        "applyStock",
        Exchange("stock"),
        &[receipt, stale, problem],
    );
    routes.check(CHANGES, "get", "changes", Empty, &[page, problem]);
    routes.check(OUTCOME, "get", "outcome", Empty, &[receipt, problem]);

    routes.check(
        FILES,
        "post",
        "uploadCreate",
        File,
        &[("104", Empty), stored, problem],
    );
    routes.check(
        UPLOAD,
        "head",
        "uploadOffset",
        Empty,
        &[empty, ("default", Empty)],
    );
    routes.check(
        UPLOAD,
        "patch",
        "uploadAppend",
        Piece,
        &[("104", Empty), stored, empty, ("409", Problem), problem],
    );
    routes.check(UPLOAD, "delete", "uploadCancel", Empty, &[empty, problem]);
    routes.check(
        FILE,
        "get",
        "download",
        Empty,
        &[("200", File), ("206", File), ("416", Problem), problem],
    );

    assert_eq!(routes.paths, json!({}), "unchecked paths or methods");
}
