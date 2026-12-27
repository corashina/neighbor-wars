//! The worker that follows the rays of light while houses break, so that no picture waits for them.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use js_sys::{Array, Float32Array, Uint8Array, Uint16Array};
use wars_render::{LightHelper, LightMaker};
use wasm_bindgen::prelude::*;
use web_sys::{Event, MessageEvent, Worker, WorkerOptions, WorkerType};

use crate::page::listen;

/// The page's end of the worker.
pub struct LightWorker {
    worker: Worker,
    /// Counts the plots. The worker sends the number back with each answer.
    plot: Rc<Cell<f64>>,
    answer: Rc<RefCell<Option<Vec<u8>>>>,
    broken: Rc<Cell<bool>>,
}

impl LightWorker {
    pub fn start() -> Result<Self, JsValue> {
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        let page = Self {
            worker: Worker::new_with_options("./light-worker.js", &options)?,
            plot: Rc::default(),
            answer: Rc::default(),
            broken: Rc::default(),
        };
        let (plot, answer) = (Rc::clone(&page.plot), Rc::clone(&page.answer));
        listen(&page.worker, "message", move |event: MessageEvent| {
            let message: Array = event.data().unchecked_into();
            // An answer about a fight that the player left comes too late.
            if message.get(0).as_f64() == Some(plot.get()) {
                let texels: Uint8Array = message.get(1).unchecked_into();
                answer.replace(Some(texels.to_vec()));
            }
        })?;
        let broken = Rc::clone(&page.broken);
        listen(&page.worker, "error", move |_: Event| {
            broken.set(true);
            web_sys::console::warn_1(&"The worker for the light stopped.".into());
        })?;
        // The worker reuses the compiled program, so it does not download or compile it again.
        page.worker.post_message(&wasm_bindgen::module())?;
        Ok(page)
    }

    fn send(&self, message: &Array) {
        if self.worker.post_message(message).is_err() {
            self.broken.set(true);
        }
    }
}

impl LightHelper for LightWorker {
    fn set_up(&mut self, numbers: &[f32], cells: &[u16]) {
        self.plot.set(self.plot.get() + 1.0);
        self.answer.replace(None);
        let (numbers, cells) = (Float32Array::from(numbers), Uint16Array::from(cells));
        self.send(&Array::of3(&self.plot.get().into(), &numbers, &cells));
    }

    fn ask(&mut self, order: &[f32]) {
        let order = Float32Array::from(order);
        self.send(&Array::of2(&self.plot.get().into(), &order));
    }

    fn answer(&mut self) -> Option<Vec<u8>> {
        self.answer.take()
    }

    fn works(&self) -> bool {
        !self.broken.get()
    }
}

/// The worker's end: a copy of the plot.
#[wasm_bindgen]
pub struct LightPlot(LightMaker);

#[wasm_bindgen]
impl LightPlot {
    #[wasm_bindgen(constructor)]
    pub fn new(numbers: &[f32], cells: &[u16]) -> Result<LightPlot, JsError> {
        let maker = LightMaker::new(numbers, cells);
        maker.map(Self).ok_or_else(|| JsError::new("no such plot"))
    }

    pub fn look(&mut self, order: &[f32]) -> Vec<u8> {
        self.0.look(order)
    }
}
