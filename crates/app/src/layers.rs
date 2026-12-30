//! A canvas whose drawings lie on each other like sheets. The canvas of iced puts the words of all
//! its drawings above all its areas, so that what is covered shines through. Here each drawing
//! after the first has a layer of its own.

use std::marker::PhantomData;

use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, renderer};
use iced::widget::canvas::{self, Program};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse, window};

pub struct Layers<P, Message> {
    program: P,
    size: Size<Length>,
    pointer: Option<mouse::Interaction>,
    message: PhantomData<Message>,
}

/// Fills the width; as tall as asked for.
pub fn layers<P: Program<Message>, Message>(
    program: P,
    height: impl Into<Length>,
) -> Layers<P, Message> {
    Layers {
        program,
        size: Size::new(Length::Fill, height.into()),
        pointer: None,
        message: PhantomData,
    }
}

impl<P: Program<Message>, Message> Widget<Message, Theme, Renderer> for Layers<P, Message> {
    fn tag(&self) -> tree::Tag {
        struct Tag<T>(T);
        tree::Tag::of::<Tag<P::State>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(P::State::default())
    }

    fn size(&self) -> Size<Length> {
        self.size
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, self.size.width, self.size.height)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<P::State>();
        if let Some(action) = self.program.update(state, event, bounds, cursor) {
            let (message, redraw, status) = action.into_inner();
            shell.request_redraw_at(redraw);
            if let Some(message) = message {
                shell.publish(message);
            }
            if status == iced::event::Status::Captured {
                shell.capture_event();
            }
        }
        if shell.redraw_request() == window::RedrawRequest::NextFrame {
            return;
        }
        let pointer = self.program.mouse_interaction(state, bounds, cursor);
        if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            self.pointer = Some(pointer);
        } else if self.pointer.is_some_and(|last| last != pointer) {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<P::State>();
        self.program
            .mouse_interaction(state, layout.bounds(), cursor)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
    ) {
        use iced::advanced::graphics::geometry::Renderer as _;
        let bounds = layout.bounds();
        if bounds.width < 1.0 || bounds.height < 1.0 {
            return;
        }
        let state = tree.state.downcast_ref::<P::State>();
        let from = Vector::new(bounds.x, bounds.y);
        let all: Vec<canvas::Geometry> = self.program.draw(state, renderer, theme, bounds, cursor);
        for (nth, one) in all.into_iter().enumerate() {
            if nth == 0 {
                renderer.with_translation(from, |r| r.draw_geometry(one));
            } else {
                renderer.with_layer(bounds, |r| {
                    r.with_translation(from, |r| r.draw_geometry(one));
                });
            }
        }
    }
}

impl<'a, P, Message> From<Layers<P, Message>> for Element<'a, Message>
where
    P: Program<Message> + 'a,
    Message: 'a,
{
    fn from(it: Layers<P, Message>) -> Self {
        Element::new(it)
    }
}
