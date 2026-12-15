use clipboard_rs::{common::RustImage, Clipboard, ClipboardContext};
use sdl3::{
    event::{Event, WindowEvent},
    image::LoadTexture,
    keyboard::Keycode,
    rect::Rect,
    render::Texture,
    render::{Canvas, FRect},
    video::Window,
};
use skia_safe::Data;

use crate::error::ProgramError;

pub fn copy_image(clipboard: &ClipboardContext, png_image: &[u8]) -> Result<(), ProgramError> {
    clipboard.set_image(RustImage::from_bytes(png_image)?)?;
    Ok(())
}

pub fn render_image_preview(
    canvas: &mut Canvas<Window>,
    texture: &Texture<'_>,
) -> Result<(), ProgramError> {
    canvas.clear();
    canvas.set_draw_color(sdl3::pixels::Color::BLACK);
    canvas.draw_rect(canvas.viewport().into())?;

    let (width, height) = canvas.window().size();
    let tex_width = texture.width();
    let tex_height = texture.height();

    let (sx, sy) = (
        (width as f64) / (tex_width as f64),
        (height as f64) / (tex_height as f64),
    );

    if sx <= sy {
        let final_height = ((tex_height as f64) * sx) as f32;
        canvas.copy(
            texture,
            None,
            Some(FRect::new(
                0.,
                (height as f32 - final_height) / 2.,
                width as f32,
                final_height,
            )),
        )?;
    } else {
        let final_width = ((tex_width as f64) * sy) as f32;
        canvas.copy(
            texture,
            None,
            Some(FRect::new(
                (width as f32 - final_width) / 2.,
                0.,
                final_width,
                height as f32,
            )),
        )?;
    }

    canvas.present();

    Ok(())
}

pub fn run_preview(png_image: Data, width: i32, height: i32) -> Result<(), ProgramError> {
    let sdl_ctx = sdl3::init()?;
    let clipboard_ctx = ClipboardContext::new()?;
    let video_subsystem = sdl_ctx.video()?;
    let window = video_subsystem
        .window("Preview", width as u32, height as u32)
        .position_centered()
        .resizable()
        .build()?;

    let mut canvas = window.into_canvas();
    let texture_creator = canvas.texture_creator();
    let texture = texture_creator.load_texture_bytes(&png_image)?;

    render_image_preview(&mut canvas, &texture)?;

    'mainloop: loop {
        for event in sdl_ctx.event_pump()?.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    break 'mainloop;
                }

                Event::KeyDown {
                    keycode: Some(Keycode::C),
                    repeat: false,
                    ..
                } => {
                    copy_image(&clipboard_ctx, &png_image)?;
                }

                Event::Window { win_event, .. } => match win_event {
                    WindowEvent::Moved(_, _) => {
                        render_image_preview(&mut canvas, &texture)?;
                    }
                    WindowEvent::Resized(_, _) => {
                        render_image_preview(&mut canvas, &texture)?;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    Ok(())
}
