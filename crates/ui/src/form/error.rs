//! Errors of forms and of their fields.

use leptos::prelude::*;

/// A form error message; `testid` names it for the tests, `id` lets an input point at it.
#[component]
pub fn FormError(
    #[prop(into)] testid: String,
    text: String,
    #[prop(optional_no_strip)] id: Option<String>,
) -> impl IntoView {
    view! {
        <p class="form-error" role="alert" data-testid=testid id=id>
            {text}
        </p>
    }
}

/// The error of one form field, if it has one, and the attributes that tie it to its input
/// for screen readers.
#[derive(Debug)]
pub struct FieldError {
    /// The element id of the message, `<field>-error`.
    id: String,
    text: Option<String>,
}

impl FieldError {
    /// The error of the input named `field`, `None` when it has none.
    #[must_use]
    pub fn new(field: &str, text: Option<String>) -> Self {
        Self {
            id: format!("{field}-error"),
            text,
        }
    }

    /// Splits a form's `error`, a text and the input it is about, into the error of `field`
    /// when it is about `field`, and else a general error of the form.
    #[must_use]
    pub fn split(field: &str, error: Option<(String, Option<&str>)>) -> (Self, Option<String>) {
        match error {
            Some((text, Some(about))) if about == field => (Self::new(field, Some(text)), None),
            other => (Self::new(field, None), other.map(|(text, _)| text)),
        }
    }

    /// The input's `aria-invalid`: `"true"` when the field has an error, else absent.
    #[must_use]
    pub fn aria_invalid(&self) -> Option<&'static str> {
        self.text.is_some().then_some("true")
    }

    /// The input's `aria-describedby`: the message's id when the field has an error.
    #[must_use]
    pub fn aria_describedby(&self) -> Option<String> {
        self.text.is_some().then(|| self.id.clone())
    }

    /// The message, named `testid` for the tests; nothing when the field has no error.
    #[must_use]
    pub fn view(&self, testid: &str) -> Option<impl IntoView + use<>> {
        let (id, testid) = (self.id.clone(), testid.to_owned());
        self.text
            .clone()
            .map(|text| view! { <FormError testid text id=Some(id)/> })
    }
}

/// The `aria-invalid` and `aria-describedby` of a control with `error`, and its message
/// named `testid`.
pub(super) fn error_parts(
    error: Option<FieldError>,
    testid: String,
) -> (Option<&'static str>, Option<String>, Option<AnyView>) {
    error.map_or((None, None, None), |error| {
        let (invalid, describedby) = (error.aria_invalid(), error.aria_describedby());
        let message = error
            .text
            .map(|text| view! { <FormError testid text id=Some(error.id)/> }.into_any());
        (invalid, describedby, message)
    })
}
