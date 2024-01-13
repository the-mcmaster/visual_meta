#![feature(variant_count)]

use std::{
    rc::Rc,
    cell::RefCell, sync::mpsc::Sender
};
use std::panic;

use wasm_bindgen::prelude::*;
use web_sys::{
    window,
    Window, 
    Document, 
    HtmlElement,
    HtmlCanvasElement, CanvasRenderingContext2d, MouseEvent
};
mod canvas;
mod geometry;

mod prelude;

mod object;

use canvas::{Canvas, CanvasMsg};
use prelude::*;

const CANVAS_ID: &str = "backgroundCanvas";

#[derive(Clone)]
struct Enviroment {
    window: Rc<Window>,
    document: Rc<Document>,
    body: Rc<HtmlElement>
}
impl Enviroment {
    fn new() -> Self {
        let window = window().expect("Window should exist");
        let document = window.document().expect("DOM should be apart of the window");
        let body = document.body().expect("Needed to load HTML in the enviroment");
        Enviroment {
            window: Rc::new(window),
            document: Rc::new(document),
            body: Rc::new(body)
        }
    }
}

fn init(env: Rc<Enviroment>) -> Result<(HtmlCanvasElement, Sender<CanvasMsg>, Canvas)> {
    env.body.set_inner_html(format!{
        "<canvas id={} width={} height={}></canvas>",
        CANVAS_ID,
        env.window.inner_width().unwrap().as_f64().unwrap(),
        env.window.inner_height().unwrap().as_f64().unwrap()
    }.as_str());

    let canvas_ele = get_canvas(env.as_ref())?;

    let get_context_err = Err(format!{
        "could not access the 2d context of the canvas with id `{}`",
        CANVAS_ID
    });
    let context = canvas_ele
        .get_context("2d")?
        .map_or(
            get_context_err,
            Ok
        )?
        .dyn_into::<CanvasRenderingContext2d>()?;

    let (canvas_sender, canvas) = Canvas::new(context)?;

    Ok((canvas_ele, canvas_sender, canvas))
}

fn get_canvas(env: &Enviroment) -> Result<HtmlCanvasElement> {
    match env.document.get_element_by_id(CANVAS_ID) {
        Some(element) => match element.dyn_into::<HtmlCanvasElement>() {
            
            Ok(canvas) => Ok(canvas),
            _ => Err(format!{
                    "expected a `canvas` element with id `{}`, instead found some other element-type with identical id",
                    CANVAS_ID
                }.into())
        
        },
        _ => Err(format!{
                "expected a canvas element with id `{}`, but no such element exists",
                CANVAS_ID
            }.into())
    }
}

fn request_animation_frame(env: &Enviroment, f: &Closure<dyn FnMut()>) {
    env.window
        .request_animation_frame(f.as_ref().unchecked_ref())
        .expect("should register `requestAnimationFrame` OK");
}

#[wasm_bindgen(start)]
fn main() -> Result<()> {
    
    panic::set_hook(Box::new(console_error_panic_hook::hook));
    
    let env = Rc::new(Enviroment::new());

    let (canvas_element, canvas_sender, mut canvas) = init(env.clone())?;
    {
        let onmousedown = Closure::wrap(Box::new({
            let sender = canvas_sender.clone();
            move |e: MouseEvent| {
                let x = e.x() as f64;
                let y = e.y() as f64;
                _ = sender.send(CanvasMsg::MouseDown(x, y));
            }
        }) as Box<dyn FnMut(_)>);
        canvas_element.add_event_listener_with_callback("mousedown", onmousedown.as_ref().unchecked_ref())?;
        onmousedown.forget();
    }
    {
        let onmouseup = Closure::wrap(Box::new({
            let sender = canvas_sender.clone();
            move |e: MouseEvent| {
                let x = e.x() as f64;
                let y = e.y() as f64;
                _ = sender.send(CanvasMsg::MouseUp(x, y));
            }
        }) as Box<dyn FnMut(_)>);
        canvas_element.add_event_listener_with_callback("mouseup", onmouseup.as_ref().unchecked_ref())?;
        onmouseup.forget();
    }
    {
        let onmousemove = Closure::wrap(Box::new({
            let sender = canvas_sender.clone();
            move |e: MouseEvent| {
                let x = e.x() as f64;
                let y = e.y() as f64;
                _ = sender.send(CanvasMsg::MouseMove(x, y));
            }
        }) as Box<dyn FnMut(_)>);
        canvas_element.add_event_listener_with_callback("mousemove", onmousemove.as_ref().unchecked_ref())?;
        onmousemove.forget();
    }

    let main_loop_outer_hook = Rc::new(RefCell::new(None));
    let main_loop_inner_hook = main_loop_outer_hook.clone();

    canvas.add_starter();

    canvas.add_punctuation();
    canvas.add_punctuation();
    canvas.add_punctuation();
    canvas.add_punctuation();

    canvas.add_literal();
    canvas.add_literal();
    canvas.add_literal();

    canvas.add_group();
    canvas.add_group();
    canvas.add_group();
    canvas.add_group();
    canvas.add_group();
    canvas.add_group();
    
    *main_loop_outer_hook.borrow_mut() = Some({
        let env = env.clone();
        
        Closure::new(move || {

            let width = env.window.inner_width().unwrap().as_f64().unwrap();
            let height = env.window.inner_height().unwrap().as_f64().unwrap();

            gloo_console::log!(format!("{} {}", width, height));
            canvas.update();
            
            canvas.draw(width, height);

            // Schedule ourself for another requestAnimationFrame callback.
            request_animation_frame(&env, main_loop_inner_hook.borrow().as_ref().unwrap());
        })
    });
    request_animation_frame(&env, main_loop_outer_hook.borrow().as_ref().unwrap());
    
    Ok(())
}