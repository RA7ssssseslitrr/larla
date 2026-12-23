//! Every component in one page, for those who build screens. Only with `--features demo`: `#/gallery`.

use app_shared::{ApiError, ErrorCode};
use leptos::prelude::*;

use crate::icons::{Glyph, Icon};
use crate::parts::Page;
use crate::state::app;
use crate::ui::*;

#[component]
pub fn Gallery() -> impl IntoView {
    let text = RwSignal::new(String::from("Una reunión de equipo"));
    let long = RwSignal::new(String::from("Varias líneas\nque crecen solas"));
    let on = RwSignal::new(true);
    let choice = RwSignal::new(1);
    let size = RwSignal::new(40u16);
    let color = RwSignal::new(String::from("#2f6f5e"));
    let tags = RwSignal::new(vec![String::from("correo"), String::from("clientes")]);
    let order = RwSignal::new(vec!["Inicio", "Favoritos", "Bibliotecas", "Tipos"]);
    let combo = RwSignal::new(String::new());
    let dialog = RwSignal::new(None::<Place>);
    let confirm = RwSignal::new(false);
    let options = vec![
        (1, "Lista".to_owned()),
        (2, "Tarjetas".to_owned()),
        (3, "Tabla".to_owned()),
    ];
    let places = [
        "España",
        "México",
        "Argentina",
        "Colombia",
        "Brasil",
        "日本",
    ]
    .map(|p| (p.to_owned(), p.to_owned()))
    .to_vec();

    view! {
        <Page title="Components" text="Everything in src/ui, to choose from and to check by eye." wide=true>
            <Group title="Buttons">
                <div class="gallery-row">
                    <Button tone=Tone::Primary icon=Icon::Copy large=true>"Copy text"</Button>
                    <Button tone=Tone::Primary>"Save"</Button>
                    <Button icon=Icon::Edit>"Edit"</Button>
                    <Button tone=Tone::Quiet>"See all"</Button>
                    <Button tone=Tone::Danger icon=Icon::Trash>"Delete"</Button>
                    <Button disabled=true>"Not now"</Button>
                    <Button busy=true>"Saving…"</Button>
                    <IconButton icon=Icon::Settings label="Settings" on_press=|| {} />
                    <FavoriteButton on=on on_change=move |v: bool| on.set(v) />
                    <Menu
                        label="Menu"
                        arrow=true
                        items=|| {
                            vec![
                                MenuItem::new(Icon::Edit, "Edit", || {}),
                                MenuItem::option(true, "Chosen", || {}),
                                MenuItem::new(Icon::Trash, "Delete", || {}).danger().apart(),
                            ]
                        }
                    />
                    <Popover label="Popover" arrow=true content=|| view! { <p>"Anything goes here."</p> } />
                </div>
            </Group>
            <Group title="Fields">
                <div class="gallery-form">
                    <TextField label="Title" value=text hint="What people will look for" />
                    <TextField label="With a mistake" value=text error=Some("Write a title".to_owned()) />
                    <TextArea label="Several lines" value=long />
                    <Select label="View" value=choice options=options on_change=move |v: i32| choice.set(v) />
                    <Combobox label="Country" text=combo options=places on_choose=move |v: String| combo.set(v) />
                    <TagField label="Tags" values=tags on_change=move |v| tags.set(v) suggestions=vec!["ventas".to_owned()] />
                </div>
            </Group>
            <Group title="Choices">
                <div class="gallery-form">
                    <Checkbox label="Check" on=on on_change=move |v: bool| on.set(v) hint="With a line of help" />
                    <Switch label="Switch" on=on on_change=move |v: bool| on.set(v) hint="Changes at once" />
                    <Slider label="Blur" value=size on_change=move |v: u16| size.set(v) min=0 max=60 unit=" px" />
                    <ColorField
                        label="Colour"
                        value=color
                        on_change=move |v: String| color.set(v)
                        swatches=["#2a5fc4", "#2f6f5e", "#8c2f69", "#a8541c"].map(String::from).to_vec()
                    />
                    <Segmented
                        label="Segments"
                        value=choice
                        options=vec![Segment::text(1, "One"), Segment::text(2, "Two"), Segment::text(3, "Three")]
                        on_change=move |v: i32| choice.set(v)
                    />
                    <OptionCards
                        label="Options"
                        value=move || Some(choice.get())
                        options=vec![
                            OptionCard::new(1, "Keep mine", "With one line that says what will happen."),
                            OptionCard::new(2, "Keep both", "Two or three, never more."),
                        ]
                        on_change=move |v: i32| choice.set(v)
                    />
                    <div class="chips">
                        <ToggleChip label="Filter" count=12u32 on=on on_change=move |v: bool| on.set(v) />
                        <RemovableChip label="Added" on_remove=|| {} />
                        <Badge label="Badge" />
                        <Badge label="Good" mood=Mood::Good />
                        <Badge label="Careful" mood=Mood::Warn />
                        <Badge label="Bad" mood=Mood::Bad />
                    </div>
                </div>
            </Group>
            <Group title="Order">
                <SortableList
                    label="Order"
                    items=order
                    on_change=move |v| order.set(v)
                    key=|i: &&str| (*i).to_owned()
                    name=|i: &&str| (*i).to_owned()
                    row=|i: &str| i.to_owned().into_any()
                />
            </Group>
            <Group title="Lines">
                <Row title="A line" text="With its control at the right">"Yes"</Row>
                <RowButton icon=Icon::File title="A line that does something" text="One of a few ways to go on" on_press=|| {} />
            </Group>
            <p class="muted" use:few_lines>{"What others wrote, in a few lines however long it is. ".repeat(20)}</p>
            <Notice title="Information">"Something worth reading before going on."</Notice>
            <Notice mood=Mood::Warn title="Careful">"Something to look at."</Notice>
            <ErrorNotice error=ApiError::new(ErrorCode::NoConnection).detail("dns error") retry=|| {} />
            <ErrorNotice error=ApiError::new(ErrorCode::Offline) />
            <GoOnline />
            <Progress label="Copying" value=Some(40u32) />
            <Progress label="Waiting" />
            <Skeleton rows=2 />
            <div class="gallery-row">
                <Button on_press=move || dialog.set(Some(Place::Center))>"Dialog"</Button>
                <Button on_press=move || dialog.set(Some(Place::Wide))>"Wide dialog"</Button>
                <Button on_press=move || dialog.set(Some(Place::Side))>"Sheet"</Button>
                <Button on_press=move || confirm.set(true)>"Question"</Button>
                <Button on_press=|| app().toasts.done("Copied")>"Toast"</Button>
                <Button on_press=|| app().toasts.error(&ApiError::new(ErrorCode::DiskFailed).detail("EACCES"))>"Error toast"</Button>
            </div>
            <Group title="Icons">
                <ul class="gallery-icons">
                    {Icon::ALL
                        .iter()
                        .map(|(name, icon)| view! { <li><Glyph icon=*icon /><span>{*name}</span></li> })
                        .collect_view()}
                </ul>
            </Group>
            {move || {
                dialog
                    .get()
                    .map(|place| {
                        view! {
                            <Dialog title="A dialog" place on_close=move || dialog.set(None)>
                                <DialogBody>
                                    <TextField label="Name" value=text />
                                </DialogBody>
                                <DialogActions>
                                    <Button on_press=move || dialog.set(None)>"Cancel"</Button>
                                    <Button tone=Tone::Primary on_press=move || dialog.set(None)>"Save"</Button>
                                </DialogActions>
                            </Dialog>
                        }
                    })
            }}
            <Show when=move || confirm.get()>
                <Confirm
                    title="Delete this?"
                    text="It can be brought back later."
                    confirm="Delete"
                    tone=Tone::Danger
                    on_confirm=move || confirm.set(false)
                    on_close=move || confirm.set(false)
                />
            </Show>
        </Page>
    }
}
