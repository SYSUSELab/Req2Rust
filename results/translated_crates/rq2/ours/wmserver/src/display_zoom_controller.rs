use std::sync::{Arc, Mutex};
use std::collections::HashSet;
use crate::{Transform, WindowType, WMError};
use crate::window_node::{WindowRoot, WindowNodeContainer, WindowNode};
use crate::SurfaceNodeHandle;

const DISPLAY_ZOOM_MIN_SCALE: f32 = 2.0;
const DISPLAY_ZOOM_MAX_SCALE: f32 = 8.0;
const DISPLAY_ZOOM_OFF_SCALE: f32 = 1.0;

#[derive(Debug, Clone, Copy)]
struct DisplayZoomInfo {
    pivot_x: i32,
    pivot_y: i32,
    scale: f32,
    translate_x: i32,
    translate_y: i32,
}

impl Default for DisplayZoomInfo {
    fn default() -> Self {
        Self { pivot_x: 0, pivot_y: 0, scale: 1.0, translate_x: 0, translate_y: 0 }
    }
}

pub struct DisplayZoomController {
    root: Arc<Mutex<WindowRoot>>,
    zoom_info: DisplayZoomInfo,
    skipped_types: HashSet<WindowType>,
}

impl DisplayZoomController {
    pub fn new(root: Arc<Mutex<WindowRoot>>) -> Self {
        let mut skipped = HashSet::new();
        skipped.insert(WindowType::NavigationBar);
        skipped.insert(WindowType::InputMethodFloat);
        Self {
            root,
            zoom_info: DisplayZoomInfo::default(),
            skipped_types: skipped,
        }
    }

    pub fn set_anchor_and_scale(&mut self, x: i32, y: i32, scale: f32) {
        if scale <= 0.0 {
            return;
        }
        let mut effective_scale = scale;
        let candidate = self.zoom_info.scale * scale;
        if candidate < DISPLAY_ZOOM_MIN_SCALE {
            effective_scale = DISPLAY_ZOOM_MIN_SCALE / self.zoom_info.scale;
        } else if candidate > DISPLAY_ZOOM_MAX_SCALE {
            effective_scale = DISPLAY_ZOOM_MAX_SCALE / self.zoom_info.scale;
        }

        let root_guard = self.root.lock().unwrap();
        let default_display_id = root_guard.display_group_controller.get_default_display_id();
        let container = match root_guard.containers.get(&default_display_id) {
            Some(c) => c,
            None => return,
        };

        let window_nodes = container.traverse_container();

        let mut is_already_calc = false;
        for node_arc in window_nodes.iter() {
            let node = match node_arc.lock() {
                Ok(n) => n,
                Err(_) => continue,
            };
            if self.skipped_types.contains(&node.property.type_) {
                continue;
            }

            let zoom_trans = if !is_already_calc {
                let trans = calcu_zoom_trans(&*node, x, y, effective_scale, 0, 0);
                self.zoom_info.scale *= effective_scale;
                let rect = node.get_rect();
                self.zoom_info.pivot_x = rect.x + (trans.pivot_x * rect.width as f32) as i32;
                self.zoom_info.pivot_y = rect.y + (trans.pivot_y * rect.height as f32) as i32;
                self.zoom_info.translate_x = trans.translate_x as i32;
                self.zoom_info.translate_y = trans.translate_y as i32;
                is_already_calc = true;
                trans
            } else {
                calcu_zoom_trans_by_zoom_info(&*node, &self.zoom_info)
            };

            drop(node);
            // 重新锁定以修改
            let mut node_mut = node_arc.lock().unwrap();
            update_client_and_surface_zoom_info(&mut *node_mut, &zoom_trans);
        }
        // all done
    }

    pub fn off_window_zoom(&mut self) {
        let root_guard = self.root.lock().unwrap();
        let default_display_id = root_guard.display_group_controller.get_default_display_id();
        let container = match root_guard.containers.get(&default_display_id) {
            Some(c) => c,
            None => return,
        };
        self.zoom_info = DisplayZoomInfo::default();
        let window_nodes = container.traverse_container();
        for node_arc in window_nodes.iter() {
            let node = match node_arc.lock() {
                Ok(n) => n,
                Err(_) => continue,
            };
            if self.skipped_types.contains(&node.property.type_) {
                continue;
            }
            drop(node);
            let mut node_mut = node_arc.lock().unwrap();
            clear_zoom_transform_inner(&mut *node_mut);
        }
    }
}

// 3x3 matrix helpers for affine 2D transform composition
#[derive(Copy, Clone, Debug)]
struct Mat3([f32; 9]);

impl Mat3 {
    fn identity() -> Self {
        Mat3([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])
    }

    fn from_translate(tx: f32, ty: f32) -> Self {
        Mat3([1.0, 0.0, tx, 0.0, 1.0, ty, 0.0, 0.0, 1.0])
    }

    fn from_scale_translate(sx: f32, sy: f32, tx: f32, ty: f32) -> Self {
        Mat3([sx, 0.0, tx, 0.0, sy, ty, 0.0, 0.0, 1.0])
    }
}

impl std::ops::Mul for Mat3 {
    type Output = Mat3;
    fn mul(self, other: Mat3) -> Mat3 {
        let a = &self.0;
        let b = &other.0;
        // row-major multiplication
        let m00 = a[0]*b[0] + a[1]*b[3] + a[2]*b[6];
        let m01 = a[0]*b[1] + a[1]*b[4] + a[2]*b[7];
        let m02 = a[0]*b[2] + a[1]*b[5] + a[2]*b[8];
        let m10 = a[3]*b[0] + a[4]*b[3] + a[5]*b[6];
        let m11 = a[3]*b[1] + a[4]*b[4] + a[5]*b[7];
        let m12 = a[3]*b[2] + a[4]*b[5] + a[5]*b[8];
        let m20 = a[6]*b[0] + a[7]*b[3] + a[8]*b[6];
        let m21 = a[6]*b[1] + a[7]*b[4] + a[8]*b[7];
        let m22 = a[6]*b[2] + a[7]*b[5] + a[8]*b[8];
        Mat3([m00, m01, m02, m10, m11, m12, m20, m21, m22])
    }
}

fn extract_scale_translate(mat: &Mat3) -> (f32, f32, f32, f32) {
    // In a pure scale+translate matrix, diagonal entries are scale_x, scale_y
    // and last column contains translation (ignoring homogeneous division)
    (mat.0[0], mat.0[4], mat.0[2], mat.0[5])
}

fn compute_world_transform_mat3(trans: &Transform) -> Mat3 {
    Mat3::from_scale_translate(trans.scale_x, trans.scale_y, trans.translate_x, trans.translate_y)
}

fn calcu_zoom_trans(node: &WindowNode, pivot_x: i32, pivot_y: i32, scale: f32, translate_x: i32, translate_y: i32) -> Transform {
    let rect = node.get_rect();
    if rect.width == 0 || rect.height == 0 {
        return Transform::identity();
    }

    let last_zoom = node.zoom_transform;
    // Compose with existing zoom via matrices, even if identity
    let last_pivot_x = rect.x as f32 + last_zoom.pivot_x * rect.width as f32;
    let last_pivot_y = rect.y as f32 + last_zoom.pivot_y * rect.height as f32;
    let last_world_mat = Mat3::from_translate(-last_pivot_x, -last_pivot_y)
        * compute_world_transform_mat3(&last_zoom)
        * Mat3::from_translate(last_pivot_x, last_pivot_y);

    let new_pivot_x = pivot_x as f32;
    let new_pivot_y = pivot_y as f32;
    let new_zoom_trans = Transform {
        pivot_x: 0.0,
        pivot_y: 0.0,
        scale_x: scale,
        scale_y: scale,
        translate_x: translate_x as f32,
        translate_y: translate_y as f32,
        translate_z: 0.0,
        rotation: 0.0,
        rotation_x: 0.0,
        rotation_y: 0.0,
    };
    let world_mat = Mat3::from_translate(-new_pivot_x, -new_pivot_y)
        * compute_world_transform_mat3(&new_zoom_trans)
        * Mat3::from_translate(new_pivot_x, new_pivot_y);

    let final_mat = last_world_mat * world_mat;
    let (sx, sy, tx, ty) = extract_scale_translate(&final_mat);
    Transform {
        pivot_x: (0.0 - rect.x as f32) / rect.width as f32,
        pivot_y: (0.0 - rect.y as f32) / rect.height as f32,
        scale_x: sx,
        scale_y: sy,
        translate_x: tx,
        translate_y: ty,
        translate_z: 0.0,
        rotation: 0.0,
        rotation_x: 0.0,
        rotation_y: 0.0,
    }
}

fn calcu_zoom_trans_by_zoom_info(node: &WindowNode, info: &DisplayZoomInfo) -> Transform {
    let rect = node.get_rect();
    if rect.width == 0 || rect.height == 0 {
        return Transform::identity();
    }
    Transform {
        pivot_x: (info.pivot_x - rect.x) as f32 / rect.width as f32,
        pivot_y: (info.pivot_y - rect.y) as f32 / rect.height as f32,
        scale_x: info.scale,
        scale_y: info.scale,
        translate_x: info.translate_x as f32,
        translate_y: info.translate_y as f32,
        translate_z: 0.0,
        rotation: 0.0,
        rotation_x: 0.0,
        rotation_y: 0.0,
    }
}

fn update_client_and_surface_zoom_info(node: &mut WindowNode, zoom_trans: &Transform) {
    node.update_zoom_transform(zoom_trans, true);
    let surface_node = node.surface_node_or_leash();
    if !node.property.is_animate_window() {
        if let Some(surf) = surface_node {
            transform_surface_node(&surf, zoom_trans);
        }
    }
}

fn transform_surface_node(surface: &SurfaceNodeHandle, trans: &Transform) {
    surface.set_pivot_x(trans.pivot_x);
    surface.set_pivot_y(trans.pivot_y);
    surface.set_scale_x(trans.scale_x);
    surface.set_scale_y(trans.scale_y);
    surface.set_translate_x(trans.translate_x);
    surface.set_translate_y(trans.translate_y);
    surface.set_translate_z(trans.translate_z);
    surface.set_rotation_x(trans.rotation_x);
    surface.set_rotation_y(trans.rotation_y);
    surface.set_rotation(trans.rotation);
}

fn clear_zoom_transform_inner(node: &mut WindowNode) {
    let identity = Transform::identity();
    node.update_zoom_transform(&identity, false);
    let surface_node = node.surface_node_or_leash();
    if !node.property.is_animate_window() {
        if let Some(surf) = surface_node {
            transform_surface_node(&surf, &identity);
        }
    }
}
