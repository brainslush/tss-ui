//! Typical uses with fixed values, one per file in `tests/html`.

use leptos::prelude::*;

use crate::lib_under_test::{
    Button, ButtonLook, ButtonSize, Cell, CellPlace, Checkbox, ChoiceGroup, FieldError, FormError,
    HeadCell, Heading, LinkButton, LinkLook, Panel, Radio, Row, RowHead, RowList, SectionHeading,
    Select, SelectOption, StateBox, StateTone, TabLink, TabRow, TextArea, TextField, TextKind,
    TitleLine,
};

/// The error of the field `name`.
fn wrong(name: &str) -> FieldError {
    FieldError::new(name, Some("Not a valid value.".to_owned()))
}

/// The server's HTML of a view.
fn html(view: impl IntoView + 'static) -> String {
    view.into_view().to_html()
}

/// Every case: its file name and its HTML.
pub fn all() -> Vec<(&'static str, String)> {
    Owner::new().with(|| {
        let mut cases = headings();
        cases.extend(buttons());
        cases.extend(navigation());
        cases.extend(text_fields());
        cases.extend(choices());
        cases.extend(rows());
        cases
    })
}

/// The HTML of a [`TextArea`] with the text `value`.
pub fn text_area_with(value: &'static str) -> String {
    Owner::new()
        .with(|| html(view! { <TextArea label="Text" id="text" name="text" rows=3 value=value/> }))
}

fn headings() -> Vec<(&'static str, String)> {
    vec![
        (
            "title_line",
            html(view! { <TitleLine title="Title" testid="title">"right"</TitleLine> }),
        ),
        (
            "title_line_section",
            html(view! {
                <TitleLine title="Title" heading=Heading::Section testid="title">
                    <StateBox>"4 / 9"</StateBox>
                </TitleLine>
            }),
        ),
        (
            "title_line_hidden",
            html(view! {
                <TitleLine title="Title" heading=Heading::Hidden testid="title">"right"</TitleLine>
            }),
        ),
        (
            "section_heading",
            html(view! { <SectionHeading>"Section"</SectionHeading> }),
        ),
        ("panel", html(view! { <Panel title="Panel">"Body"</Panel> })),
        (
            "panel_full",
            html(view! {
                <Panel
                    title="Panel"
                    heading=Heading::Section
                    testid=Some("panel-title")
                    right=Some(view! { <a href="/back">"Back"</a> }.into_any())
                >
                    <p>"Body"</p>
                </Panel>
            }),
        ),
        ("state_box", html(view! { <StateBox>"closed"</StateBox> })),
        (
            "state_box_open",
            html(view! { <StateBox tone=StateTone::Open testid="state">"open"</StateBox> }),
        ),
        (
            "state_box_started",
            html(view! { <StateBox tone=StateTone::Started>"started"</StateBox> }),
        ),
    ]
}

fn buttons() -> Vec<(&'static str, String)> {
    vec![
        ("button", html(view! { <Button>"Save"</Button> })),
        (
            "button_full",
            html(view! {
                <Button
                    name="action"
                    value="draft"
                    formaction="/draft"
                    form="the-form"
                    label="Save as a draft"
                    testid="save"
                >
                    "Save"
                </Button>
            }),
        ),
        (
            "button_fill",
            html(view! { <Button look=ButtonLook::Fill>"Close"</Button> }),
        ),
        (
            "button_quiet_full",
            html(view! {
                <Button
                    look=ButtonLook::Quiet
                    name="action"
                    value="out"
                    formaction="/out"
                    form="the-form"
                    label="Log out"
                    testid="out"
                >
                    "Out"
                </Button>
            }),
        ),
        (
            "link_button",
            html(view! { <LinkButton href="/go">"Go"</LinkButton> }),
        ),
        (
            "link_button_quiet",
            html(view! { <LinkButton href="/go" look=LinkLook::Quiet>"Go"</LinkButton> }),
        ),
        (
            "link_button_compact",
            html(view! { <LinkButton href="/go" size=ButtonSize::Compact>"Go"</LinkButton> }),
        ),
        (
            "link_button_full",
            html(view! {
                <LinkButton
                    href=String::from("/go")
                    look=LinkLook::Quiet
                    size=ButtonSize::Compact
                    testid="go"
                >
                    "Go"
                </LinkButton>
            }),
        ),
    ]
}

fn navigation() -> Vec<(&'static str, String)> {
    vec![
        (
            "tabs",
            html(view! {
                <TabRow label="Pages">
                    <TabLink href="/one" current=true>"One"</TabLink>
                    <TabLink href="/two" current=false>"Two"</TabLink>
                </TabRow>
            }),
        ),
        (
            "tabs_full",
            html(view! {
                <TabRow label="Pages" class="section-tabs" testid="tabs">
                    <TabLink href="/one" current=false testid="tab-one">"One"</TabLink>
                </TabRow>
            }),
        ),
    ]
}

fn text_fields() -> Vec<(&'static str, String)> {
    let kind = |kind| html(view! { <TextField label="Field" id="field" name="field" kind=kind/> });
    vec![
        (
            "form_error",
            html(view! { <FormError testid="error" text="Wrong.".to_owned()/> }),
        ),
        (
            "form_error_id",
            html(view! {
                <FormError testid="error" text="Wrong.".to_owned() id=Some("the-id".to_owned())/>
            }),
        ),
        ("field_error_view", html(wrong("field").view("error"))),
        (
            "field_error_none",
            html(FieldError::new("field", None).view("error")),
        ),
        ("text_field", kind(TextKind::Text)),
        ("text_field_email", kind(TextKind::Email)),
        ("text_field_digits", kind(TextKind::Digits)),
        ("text_field_count", kind(TextKind::Count)),
        ("text_field_url", kind(TextKind::Url)),
        ("text_field_date_time", kind(TextKind::DateTime)),
        (
            "text_field_full",
            html(view! {
                <TextField
                    label="Field"
                    id="field"
                    name="field"
                    kind=TextKind::Count
                    value="12"
                    autocomplete="off"
                    required=true
                    maxlength=5
                    step="1"
                    hint="A hint"
                    testid="field"
                    error=wrong("field")
                    error_testid="field-error"
                />
            }),
        ),
        (
            "text_area",
            html(view! { <TextArea label="Text" id="text" name="text" rows=3 value="Some text"/> }),
        ),
        (
            "text_area_full",
            html(view! {
                <TextArea
                    label="Text"
                    id="text"
                    name="text"
                    rows=3
                    value="Text"
                    testid="text"
                    error=wrong("text")
                    error_testid="text-error"
                />
            }),
        ),
    ]
}

fn choices() -> Vec<(&'static str, String)> {
    vec![
        (
            "select",
            html(view! {
                <Select label="Pick" name="pick">
                    <SelectOption value="a">"A"</SelectOption>
                    <SelectOption value="b" selected=true>"B"</SelectOption>
                </Select>
            }),
        ),
        (
            "select_full",
            html(view! {
                <Select
                    label="Pick"
                    id="pick"
                    name="pick"
                    hint="A hint"
                    testid="pick"
                    error=wrong("pick")
                    error_testid="pick-error"
                >
                    <SelectOption value="a">"A"</SelectOption>
                </Select>
            }),
        ),
        (
            "checkbox",
            html(view! { <Checkbox name="sure">"Sure"</Checkbox> }),
        ),
        (
            "checkbox_full",
            html(view! {
                <Checkbox
                    name="sure"
                    value="yes"
                    checked=true
                    required=true
                    disabled=true
                    id="sure"
                    class="wide"
                    title="Really"
                    testid="sure"
                    label_testid="sure-label"
                    error=wrong("sure")
                    error_testid="sure-error"
                >
                    "Sure"
                </Checkbox>
            }),
        ),
        (
            "choice_group",
            html(view! {
                <ChoiceGroup legend="Which?">
                    <Radio name="which" value="a">"A"</Radio>
                    <Radio name="which" value="b" checked=true required=true testid="which-b">
                        "B"
                    </Radio>
                </ChoiceGroup>
            }),
        ),
        (
            "choice_group_full",
            html(view! {
                <ChoiceGroup
                    legend="Which?"
                    id="which"
                    error=wrong("which")
                    error_testid="which-error"
                >
                    <Radio name="which" value="a">"A"</Radio>
                </ChoiceGroup>
            }),
        ),
    ]
}

fn rows() -> Vec<(&'static str, String)> {
    vec![
        (
            "row_list",
            html(view! {
                <RowList class="things">
                    <RowHead>
                        <HeadCell>"Name"</HeadCell>
                        <HeadCell place=CellPlace::End>""</HeadCell>
                    </RowHead>
                    <Row>
                        <Cell>"One"</Cell>
                        <Cell place=CellPlace::Meta>"meta"</Cell>
                        <Cell place=CellPlace::Status>"state"</Cell>
                        <Cell place=CellPlace::End/>
                    </Row>
                </RowList>
            }),
        ),
        (
            "row_list_full",
            html(view! {
                <RowList class="things" testid="list">
                    <RowHead testid="head">
                        <HeadCell
                            place=CellPlace::Meta
                            class="count"
                            aria_sort="ascending"
                            testid="head-count"
                        >
                            "Count"
                        </HeadCell>
                    </RowHead>
                    <Row testid="row">
                        <Cell place=CellPlace::Meta class="count" title="Twelve" testid="cell">
                            "12"
                        </Cell>
                    </Row>
                </RowList>
            }),
        ),
    ]
}
