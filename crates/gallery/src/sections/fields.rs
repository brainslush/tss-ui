//! Text inputs and the errors of a form.

use leptos::prelude::*;
use tss_ui::{FormError, TextArea, TextField, TextKind};

use super::{Part, wrong};

#[component]
pub fn Fields() -> impl IntoView {
    view! {
        <Part id="form-error" name="FormError">
            <FormError testid="form-error" text="The form could not be saved.".to_owned()/>
        </Part>
        <Part id="text-field" name="TextField">
            <form class="form">
                <TextField label="Text" id="text" name="text" value="Some text"/>
                <TextField label="Email" id="email" name="email" kind=TextKind::Email/>
                <TextField
                    label="Digits"
                    id="digits"
                    name="digits"
                    kind=TextKind::Digits
                    hint="Six digits, from the mail you got."
                />
                <TextField label="Count" id="count" name="count" kind=TextKind::Count value="12"/>
                <TextField label="Address" id="url" name="url" kind=TextKind::Url/>
                <TextField label="Date" id="date" name="date" kind=TextKind::DateTime/>
                <TextField
                    label="With an error"
                    id="wrong"
                    name="wrong"
                    value="wrong"
                    error=wrong("wrong")
                    error_testid="wrong-error"
                />
            </form>
        </Part>
        <Part id="text-area" name="TextArea">
            <form class="form">
                <TextArea label="Several lines" id="area" name="area" rows=3 value="Line one"/>
                <TextArea
                    label="With an error"
                    id="area-wrong"
                    name="area-wrong"
                    rows=2
                    value=""
                    error=wrong("area-wrong")
                    error_testid="area-wrong-error"
                />
            </form>
        </Part>
    }
}
