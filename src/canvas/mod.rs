use std::sync::mpsc::{channel, Sender, Receiver};
use web_sys::CanvasRenderingContext2d;
use crate::{
    prelude::*,
    object::ObjectHandler
};

#[allow(clippy::enum_variant_names)]
pub enum CanvasMsg {
    MouseDown(f64, f64),
    MouseMove(f64, f64),
    MouseUp(f64, f64)
}

pub struct Canvas {
    context: CanvasRenderingContext2d,
    canvas_receiver: Receiver<CanvasMsg>,
    objects: ObjectHandler
}

impl Canvas {
    pub fn new(ctx: CanvasRenderingContext2d) -> Result<(Sender<CanvasMsg>, Self)> {
        let (canvas_sender, canvas_receiver) = channel();
        Ok((
            canvas_sender,
            Canvas {
                context: ctx,
                canvas_receiver,
                objects: Default::default()
            }
        ))
    }

    pub fn draw(&self, screen_width: f64, screen_height: f64) {
        self.context.clear_rect(0.0, 0.0, screen_width, screen_height);

        self.objects.draw(&self.context);
    }

    pub fn update(&mut self) {
        for event in self.canvas_receiver.try_iter() {
            self.objects.canvas_update(event)
        }
    }
}
impl Canvas {
    
    pub fn add_group(&mut self) {
        self.objects.create_group();
    }
    
    pub fn add_literal(&mut self) {
        self.objects.create_literal();
    }
    
    pub fn add_punctuation(&mut self) {
        self.objects.create_punctuation()
    }
    
    pub fn add_starter(&mut self) {
        self.objects.create_starter()
    }
}

pub trait Draw {
    fn draw(&self, ctx: &CanvasRenderingContext2d);
}