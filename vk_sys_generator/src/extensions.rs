use crate::{
    ERROR, IMAGE_LAYOUT, INSTANCE_CREATE_FLAGS, RESULT,
    parts::*,
    rs_item::RustCodeEmitter,
    v1_1::{VK_KHR_DEVICE_GROUP, VK_KHR_EXTERNAL_MEMORY, VK_KHR_EXTERNAL_MEMORY_CAPABILITIES},
    v1_3::VK_KHR_FORMAT_FEATURE_FLAGS_2,
};

pub fn emit(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    emit_surface(emitter);
    emit_win32_surface(emitter);
    emit_xlib_surface(emitter);
    emit_xcb_surface(emitter);
    emit_wayland_surface(emitter);
    emit_android_surface(emitter);
    emit_metal_surface(emitter);
    emit_display(emitter);
    emit_swapchain(emitter);
    emit_debug_report(emitter);
    emit_debug_utils(emitter);
    emit_get_surface_capabilities2(emitter);
    emit_portability_enumeration(emitter);
    emit_win32_keyed_mutex(emitter);
}

pub const VK_EXT_VALIDATION_CACHE: &Extension = &Extension::ext("validation_cache", 1, 161);
pub const VK_EXT_VALIDATION_FLAGS: &Extension = &Extension::ext("validation_flags", 1, 62);
pub const VK_EXT_BLEND_OPERATION_ADVANCED: &Extension = &Extension::ext("blend_operation_advanced", 2, 149);
const VK_EXT_ACQUIRE_DRM_DISPLAY: &Extension = &Extension::ext("acquire_drm_display", 1, 286);
const VK_EXT_ACQUIRE_XLIB_DISPLAY: &Extension = &Extension::ext("acquire_xlib_display", 1, 90);
const VK_EXT_LAYER_SETTINGS: &Extension = &Extension::ext("layer_settings", 2, 497);
const VK_EXT_DESCRIPTOR_BUFFER: &Extension = &Extension::ext("descriptor_buffer", 1, 317);
const VK_EXT_IMAGE_DRM_FORMAT_MODIFIER: &Extension = &Extension::ext("image_drm_format_modifier", 1, 159);
const VK_EXT_METAL_OBJECTS: &Extension = &Extension::ext("metal_objects", 2, 312);
const VK_MVK_MACOS_SURFACE: &Extension = &Extension::new("MVK", "macos_surface", 2, 124);
const VK_MVK_IOS_SURFACE: &Extension = &Extension::new("MVK", "ios_surface", 2, 123);
const VK_EXT_DEPTH_RANGE_UNRESTRICTED: &Extension = &Extension::ext("depth_range_unrestricted", 1, 14);
const VK_EXT_DIRECT_MODE_DISPLAY: &Extension = &Extension::ext("direct_mode_display", 1, 89);
pub const VK_KHR_DISPLAY_SWAPCHAIN: &Extension = &Extension::khr("display_swapchain", 10, 4);
const VK_EXT_EXTERNAL_MEMORY_DMA_BUF: &Extension = &Extension::ext("external_memory_dma_buf", 1, 126);
const VK_IMG_FILTER_CUBIC: &Extension = &Extension::new("IMG", "filter_cubic", 1, 16);
const VK_IMG_FORMAT_PVRTC: &Extension = &Extension::new("IMG", "format_pvrtc", 1, 55);
const VK_NVX_MULTIVIEW_PER_VIEW_ATTRIBUTES: &Extension = &Extension::new("NVX", "multiview_per_view_attributes", 1, 98);
const VK_EXT_POST_DEPTH_COVERAGE: &Extension = &Extension::ext("post_depth_coverage", 1, 156);
const VK_EXT_QUEUE_FAMILY_FOREIGN: &Extension = &Extension::ext("queue_family_foreign", 1, 127);
const VK_EXT_SWAPCHAIN_COLORSPACE: &Extension = &Extension::ext("swapchain_colorspace", 3, 105);
pub const VK_KHR_MAINTENANCE_7: &Extension = &Extension::khr("maintenance7", 1, 563);
pub const VK_KHR_MAINTENANCE_8: &Extension = &Extension::khr("maintenance8", 1, 575);
pub const VK_KHR_MAINTENANCE_9: &Extension = &Extension::khr("maintenance9", 1, 585);
const VK_EXT_FULL_SCREEN_EXCLUSIVE: &Extension = &Extension::ext("full_screen_exclusive", 4, 256);
pub const VK_KHR_EXTERNAL_MEMORY_WIN32: &Extension = &Extension::khr("external_memory_win32", 1, 74);
pub const VK_KHR_EXTERNAL_MEMORY_FD: &Extension = &Extension::khr("external_memory_fd", 1, 75);
pub const VK_KHR_EXTERNAL_SEMAPHORE_WIN32: &Extension = &Extension::khr("external_semaphore_win32", 1, 79);
pub const VK_KHR_EXTERNAL_SEMAPHORE_FD: &Extension = &Extension::khr("external_semaphore_fd", 1, 80);
pub const VK_KHR_EXTERNAL_FENCE_WIN32: &Extension = &Extension::khr("external_fence_win32", 1, 115);
pub const VK_KHR_EXTERNAL_FENCE_FD: &Extension = &Extension::khr("external_fence_fd", 1, 116);
pub const VK_EXT_EXTERNAL_MEMORY_HOST: &Extension = &Extension::ext("external_memory_host", 1, 179);
pub const VK_EXT_VERTEX_ATTRIBUTE_DIVISOR: &Extension = &Extension::ext("vertex_attribute_divisor", 1, 191);
pub const VK_EXT_SAMPLE_LOCATIONS: &Extension = &Extension::ext("sample_locations", 1, 144);
pub const VK_EXT_GLOBAL_PRIORITY: &Extension = &Extension::ext("global_priority", 2, 175);
pub const VK_EXT_HDR_METADATA: &Extension = &Extension::ext("hdr_metadata", 1, 106);
pub const VK_EXT_DISPLAY_CONTROL: &Extension = &Extension::ext("display_control", 1, 92);
pub const VK_GOOGLE_DISPLAY_TIMING: &Extension = &Extension::new("GOOGLE", "display_timing", 1, 93);
pub const VK_KHR_SHARED_PRESENTABLE_IMAGE: &Extension = &Extension::khr("shared_presentable_image", 1, 112);
pub const VK_NN_VI_SURFACE: &Extension = &Extension::new("NN", "vi_surface", 1, 63);
pub const VK_EXT_DISPLAY_SURFACE_COUNTER: &Extension = &Extension::ext("display_surface_counter", 1, 91);
pub const VK_EXT_DEBUG_MARKER: &Extension = &Extension::ext("debug_marker", 4, 23);
pub const VK_EXT_CONSERVATIVE_RASTERIZATION: &Extension = &Extension::ext("conservative_rasterization", 1, 102);
pub const VK_EXT_DISCARD_RECTANGLES: &Extension = &Extension::ext("discard_rectangles", 1, 100);
pub const VK_KHR_INCREMENTAL_PRESENT: &Extension = &Extension::khr("incremental_present", 1, 85);

// AMD extensions
const VK_AMD_BUFFER_MARKER: &Extension = &Extension::new("AMD", "buffer_marker", 1, 180);
const VK_AMD_DRAW_INDIRECT_COUNT: &Extension = &Extension::new("AMD", "draw_indirect_count", 1, 34);
const VK_AMD_GCN_SHADER: &Extension = &Extension::new("AMD", "gcn_shader", 1, 26);
const VK_AMD_GPU_SHADER_HALF_FLOAT: &Extension = &Extension::new("AMD", "gpu_shader_half_float", 1, 37);
const VK_AMD_GPU_SHADER_INT16: &Extension = &Extension::new("AMD", "gpu_shader_int16", 1, 133);
const VK_AMD_MIXED_ATTACHMENT_SAMPLES: &Extension = &Extension::new("AMD", "mixed_attachment_samples", 1, 137);
const VK_AMD_NEGATIVE_VIEWPORT_HEIGHT: &Extension = &Extension::new("AMD", "negative_viewport_height", 1, 36);
const VK_AMD_SHADER_BALLOT: &Extension = &Extension::new("AMD", "shader_ballot", 1, 38);
const VK_AMD_SHADER_EXPLICIT_VERTEX_PARAMETER: &Extension =
    &Extension::new("AMD", "shader_explicit_vertex_parameter", 1, 22);
const VK_AMD_SHADER_FRAGMENT_MASK: &Extension = &Extension::new("AMD", "shader_fragment_mask", 1, 138);
const VK_AMD_SHADER_IMAGE_LOAD_STORE_LOD: &Extension = &Extension::new("AMD", "shader_image_load_store_lod", 1, 47);
const VK_AMD_SHADER_TRINARY_MINMAX: &Extension = &Extension::new("AMD", "shader_trinary_minmax", 1, 21);
const VK_AMD_SHADER_INFO: &Extension = &Extension::new("AMD", "shader_info", 1, 43);
const VK_AMD_RASTERIZATION_ORDER: &Extension = &Extension::new("AMD", "rasterization_order", 1, 19);
const VK_AMD_TEXTURE_GATHER_BIAS_LOD: &Extension = &Extension::new("AMD", "texture_gather_bias_lod", 1, 42);

// NV extensions
pub const VK_NV_ACQUIRE_WINRT_DISPLAY: &Extension = &Extension::new("NV", "acquire_winrt_display", 1, 346);
pub const VK_NV_GEOMETRY_SHADER_PASSTHROUGH: &Extension = &Extension::new("NV", "geometry_shader_passthrough", 1, 96);
pub const VK_NV_GLSL_SHADER: &Extension = &Extension::new("NV", "glsl_shader", 1, 13);
pub const VK_NV_SAMPLE_MASK_OVERRIDE_COVERAGE: &Extension =
    &Extension::new("NV", "sample_mask_override_coverage", 1, 95);
pub const VK_NV_VIEWPORT_ARRAY2: &Extension = &Extension::new("NV", "viewport_array2", 1, 97);
pub const VK_NV_VIEWPORT_SWIZZLE: &Extension = &Extension::new("NV", "viewport_swizzle", 1, 99);
pub const VK_NV_FRAGMENT_COVERAGE_TO_COLOR: &Extension = &Extension::new("NV", "fragment_coverage_to_color", 1, 150);
pub const VK_NV_FRAMEBUFFER_MIXED_SAMPLES: &Extension = &Extension::new("NV", "framebuffer_mixed_samples", 1, 153);
pub const VK_NV_CLIP_SPACE_W_SCALING: &Extension = &Extension::new("NV", "clip_space_w_scaling", 1, 88);
pub const VK_NV_FILL_RECTANGLE: &Extension = &Extension::new("NV", "fill_rectangle", 1, 154);

pub const VK_KHR_SURFACE: &Extension = &Extension::khr("surface", 25, 1);
const COMPOSITE_ALPHA_FLAGS: &BitmaskType =
    &BitmaskType::new("CompositeAlphaFlags", "CompositeAlphaFlagBits", "COMPOSITE_ALPHA").extension(VK_KHR_SURFACE);
const SURFACE_TRANSFORM_FLAGS: &BitmaskType =
    &BitmaskType::new("SurfaceTransformFlags", "SurfaceTransformFlagBits", "SURFACE_TRANSFORM")
        .extension(VK_KHR_SURFACE);
pub const COLOR_SPACE: &EnumType = &EnumType::new("ColorSpace", "COLOR_SPACE").extension(VK_KHR_SURFACE);
pub const PRESENT_MODE: &EnumType = &EnumType::new("PresentMode", "PRESENT_MODE").extension(VK_KHR_SURFACE);
const SURFACE_CAPABILITIES: &Struct = &Struct::new(
    "SurfaceCapabilities",
    &[
        Struct::member("minImageCount", "u32"),
        Struct::member("maxImageCount", "u32"),
        Struct::member("currentExtent", "VkExtent2D"),
        Struct::member("minImageExtent", "VkExtent2D"),
        Struct::member("maxImageExtent", "VkExtent2D"),
        Struct::member("maxImageArrayLayers", "u32"),
        Struct::member("supportedTransforms", "VkSurfaceTransformFlagsKHR"),
        Struct::member("currentTransform", "VkSurfaceTransformFlagBitsKHR"),
        Struct::member("supportedCompositeAlpha", "VkCompositeAlphaFlagsKHR"),
        Struct::member("supportedUsageFlags", "VkImageUsageFlags"),
    ],
)
.extensions(&[VK_KHR_SURFACE]);
const SURFACE_FORMAT: &Struct = &Struct::new(
    "SurfaceFormat",
    &[
        Struct::member("format", "VkFormat"),
        Struct::member("colorSpace", "VkColorSpaceKHR"),
    ],
)
.copyable()
.extensions(&[VK_KHR_SURFACE]);
fn emit_surface(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_SURFACE.header_constants().emit(emitter);

    ERROR
        .member("SURFACE_LOST", 0)
        .neg()
        .extension(VK_KHR_SURFACE)
        .emit(emitter);
    ERROR
        .member("NATIVE_WINDOW_IN_USE", 1)
        .neg()
        .extension(VK_KHR_SURFACE)
        .emit(emitter);

    COLOR_SPACE.emit(emitter);
    COLOR_SPACE
        .member("SRGB_NONLINEAR", 0)
        .override_extension_number(0)
        .emit(emitter);

    PRESENT_MODE.emit(emitter);
    PRESENT_MODE
        .member("IMMEDIATE", 0)
        .override_extension_number(0)
        .emit(emitter);
    PRESENT_MODE
        .member("MAILBOX", 1)
        .override_extension_number(0)
        .emit(emitter);
    PRESENT_MODE
        .member("FIFO", 2)
        .override_extension_number(0)
        .emit(emitter);
    PRESENT_MODE
        .member("FIFO_RELAXED", 3)
        .override_extension_number(0)
        .emit(emitter);

    COMPOSITE_ALPHA_FLAGS.emit(emitter);
    COMPOSITE_ALPHA_FLAGS.entry("OPAQUE", 0).emit(emitter);
    COMPOSITE_ALPHA_FLAGS.entry("PRE_MULTIPLIED", 1).emit(emitter);
    COMPOSITE_ALPHA_FLAGS.entry("POST_MULTIPLIED", 2).emit(emitter);
    COMPOSITE_ALPHA_FLAGS.entry("INHERIT", 3).emit(emitter);

    SURFACE_TRANSFORM_FLAGS.emit(emitter);
    SURFACE_TRANSFORM_FLAGS.entry("IDENTITY", 0).emit(emitter);
    SURFACE_TRANSFORM_FLAGS.entry("ROTATE_90", 1).emit(emitter);
    SURFACE_TRANSFORM_FLAGS.entry("ROTATE_180", 2).emit(emitter);
    SURFACE_TRANSFORM_FLAGS.entry("ROTATE_270", 3).emit(emitter);
    SURFACE_TRANSFORM_FLAGS.entry("HORIZONTAL_MIRROR", 4).emit(emitter);
    SURFACE_TRANSFORM_FLAGS
        .entry("HORIZONTAL_MIRROR_ROTATE_90", 5)
        .emit(emitter);
    SURFACE_TRANSFORM_FLAGS
        .entry("HORIZONTAL_MIRROR_ROTATE_180", 6)
        .emit(emitter);
    SURFACE_TRANSFORM_FLAGS
        .entry("HORIZONTAL_MIRROR_ROTATE_270", 7)
        .emit(emitter);
    SURFACE_TRANSFORM_FLAGS.entry("INHERIT", 8).emit(emitter);

    SURFACE_CAPABILITIES.emit(emitter);
    SURFACE_FORMAT.emit(emitter);

    Command::new(
        "DestroySurface",
        &[
            ("instance", "VkInstance"),
            ("surface", "VkSurfaceKHR"),
            ("pAllocator", "*const VkAllocationCallbacks"),
        ],
    )
    .static_callable()
    .extension(VK_KHR_SURFACE)
    .emit(emitter);
    Command::new(
        "GetPhysicalDeviceSurfaceSupport",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("queueFamilyIndex", "u32"),
            ("surface", "VkSurfaceKHR"),
            ("pSupported", "*mut VkBool32"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_SURFACE)
    .emit(emitter);
    Command::new(
        "GetPhysicalDeviceSurfaceCapabilities",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("surface", "VkSurfaceKHR"),
            ("pSurfaceCapabilities", "*mut VkSurfaceCapabilitiesKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_SURFACE)
    .emit(emitter);
    Command::new(
        "GetPhysicalDeviceSurfaceFormats",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("surface", "VkSurfaceKHR"),
            ("pSurfaceFormatsCount", "*mut u32"),
            ("pSurfaceFormats", "*mut VkSurfaceFormatKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_SURFACE)
    .emit(emitter);
    Command::new(
        "GetPhysicalDeviceSurfacePresentModes",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("surface", "VkSurfaceKHR"),
            ("pPresentModeCount", "*mut u32"),
            ("pPresentModes", "*mut VkPresentModeKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_SURFACE)
    .emit(emitter);
}

pub const VK_KHR_WIN32_SURFACE: &Extension = &Extension::khr("win32_surface", 6, 10);
const WIN32_SURFACE_CREATE_FLAGS: &BitmaskType = &BitmaskType::new(
    "Win32SurfaceCreateFlags",
    "Win32SurfaceCreateFlagBits",
    "WIN32_SURFACE_CREATE",
)
.extension(VK_KHR_WIN32_SURFACE);
const WIN32_SURFACE_CREATE_INFO: &Struct = &Struct::typed(
    "Win32SurfaceCreateInfo",
    "WIN32_SURFACE_CREATE_INFO",
    VK_KHR_WIN32_SURFACE.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkWin32SurfaceCreateFlagsKHR"),
        Struct::member("hinstance", "windows::Win32::Foundation::HINSTANCE"),
        Struct::member("hwnd", "windows::Win32::Foundation::HWND"),
    ],
)
.extensions(&[VK_KHR_WIN32_SURFACE]);
fn emit_win32_surface(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_WIN32_SURFACE.header_constants().emit(emitter);

    WIN32_SURFACE_CREATE_FLAGS.emit(emitter);
    WIN32_SURFACE_CREATE_INFO.emit(emitter);

    Command::new(
        "GetPhysicalDeviceWin32PresentationSupport",
        &[("physicalDevice", "VkPhysicalDevice"), ("queueFamilyIndex", "u32")],
    )
    .returns("VkBool32")
    .static_callable()
    .extension(VK_KHR_WIN32_SURFACE)
    .emit(emitter);
    Command::new(
        "CreateWin32Surface",
        &[
            ("instance", "VkInstance"),
            ("pCreateInfo", "*const VkWin32SurfaceCreateInfoKHR"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pSurface", "*mut VkSurfaceKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_WIN32_SURFACE)
    .emit(emitter);
}

pub const VK_KHR_XLIB_SURFACE: &Extension = &Extension::khr("xlib_surface", 6, 5);
const XLIB_SURFACE_CREATE_FLAGS: &BitmaskType = &BitmaskType::new(
    "XlibSurfaceCreateFlags",
    "XlibSurfaceCreateFlagBits",
    "XLIB_SURFACE_CREATE",
)
.extension(VK_KHR_XLIB_SURFACE);
const XLIB_SURFACE_CREATE_INFO: &Struct = &Struct::typed(
    "XlibSurfaceCreateInfo",
    "XLIB_SURFACE_CREATE_INFO",
    VK_KHR_XLIB_SURFACE.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkXlibSurfaceCreateFlagsKHR"),
        Struct::member("dpy", "*mut x11::xlib::Display"),
        Struct::member("window", "x11::xlib::Window"),
    ],
)
.extensions(&[VK_KHR_XLIB_SURFACE]);
fn emit_xlib_surface(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_XLIB_SURFACE.header_constants().emit(emitter);

    XLIB_SURFACE_CREATE_FLAGS.emit(emitter);
    XLIB_SURFACE_CREATE_INFO.emit(emitter);

    Command::new(
        "GetPhysicalDeviceXlibPresentationSupport",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("queueFamilyIndex", "u32"),
            ("dpy", "*mut x11::xlib::Display"),
            ("visualID", "x11::xlib::VisualID"),
        ],
    )
    .returns("VkBool32")
    .static_callable()
    .extension(VK_KHR_XLIB_SURFACE)
    .emit(emitter);
    Command::new(
        "CreateXlibSurface",
        &[
            ("instance", "VkInstance"),
            ("pCreateInfo", "*const VkXlibSurfaceCreateInfoKHR"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pSurface", "*mut VkSurfaceKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_XLIB_SURFACE)
    .emit(emitter);
}

pub const VK_KHR_XCB_SURFACE: &Extension = &Extension::khr("xcb_surface", 6, 6);
const XCB_SURFACE_CREATE_FLAGS: &BitmaskType = &BitmaskType::new(
    "XcbSurfaceCreateFlags",
    "XcbSurfaceCreateFlagBits",
    "XCB_SURFACE_CREATE",
)
.extension(VK_KHR_XCB_SURFACE);
const XCB_SURFACE_CREATE_INFO: &Struct = &Struct::typed(
    "XcbSurfaceCreateInfo",
    "XCB_SURFACE_CREATE_INFO",
    VK_KHR_XCB_SURFACE.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkXcbSurfaceCreateFlagsKHR"),
        Struct::member("connection", "*mut xcb::ffi::xcb_connection_t"),
        Struct::member("window", "xcb::x::Window"),
    ],
)
.extensions(&[VK_KHR_XCB_SURFACE]);
fn emit_xcb_surface(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_XCB_SURFACE.header_constants().emit(emitter);

    XCB_SURFACE_CREATE_FLAGS.emit(emitter);
    XCB_SURFACE_CREATE_INFO.emit(emitter);

    Command::new(
        "GetPhysicalDeviceXcbPresentationSupport",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("queueFamilyIndex", "u32"),
            ("connection", "*mut xcb::ffi::xcb_connection_t"),
            ("visual_id", "xcb::x::Visualid"),
        ],
    )
    .returns("VkBool32")
    .static_callable()
    .extension(VK_KHR_XCB_SURFACE)
    .emit(emitter);
    Command::new(
        "CreateXcbSurface",
        &[
            ("instance", "VkInstance"),
            ("pCreateInfo", "*const VkXcbSurfaceCreateInfoKHR"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pSurface", "*mut VkSurfaceKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_XCB_SURFACE)
    .emit(emitter);
}

pub const VK_KHR_WAYLAND_SURFACE: &Extension = &Extension::khr("wayland_surface", 6, 7);
const WAYLAND_SURFACE_CREATE_FLAGS: &BitmaskType = &BitmaskType::new(
    "WaylandSurfaceCreateFlags",
    "WaylandSurfaceCreateFlagBits",
    "WAYLAND_SURFACE_CREATE",
)
.extension(VK_KHR_WAYLAND_SURFACE);
const WAYLAND_SURFACE_CREATE_INFO: &Struct = &Struct::typed(
    "WaylandSurfaceCreateInfo",
    "WAYLAND_SURFACE_CREATE_INFO",
    VK_KHR_WAYLAND_SURFACE.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkWaylandSurfaceCreateFlagsKHR"),
        Struct::member("display", "*mut core::ffi::c_void"),
        Struct::member("surface", "*mut core::ffi::c_void"),
    ],
)
.extensions(&[VK_KHR_WAYLAND_SURFACE]);
fn emit_wayland_surface(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_WAYLAND_SURFACE.header_constants().emit(emitter);

    WAYLAND_SURFACE_CREATE_FLAGS.emit(emitter);
    WAYLAND_SURFACE_CREATE_INFO.emit(emitter);

    Command::new(
        "GetPhysicalDeviceWaylandPresentationSupport",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("queueFamilyIndex", "u32"),
            ("display", "*mut core::ffi::c_void"),
        ],
    )
    .returns("VkBool32")
    .static_callable()
    .extension(VK_KHR_WAYLAND_SURFACE)
    .emit(emitter);
    Command::new(
        "CreateWaylandSurface",
        &[
            ("instance", "VkInstance"),
            ("pCreateInfo", "*const VkWaylandSurfaceCreateInfoKHR"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pSurface", "*mut VkSurfaceKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_WAYLAND_SURFACE)
    .emit(emitter);
}

pub const VK_KHR_ANDROID_SURFACE: &Extension = &Extension::khr("android_surface", 6, 9);
const ANDROID_SURFACE_CREATE_FLAGS: &BitmaskType = &BitmaskType::new(
    "AndroidSurfaceCreateFlags",
    "AndroidSurfaceCreateFlagBits",
    "ANDROID_SURFACE_CREATE",
)
.extension(VK_KHR_ANDROID_SURFACE);
const ANDROID_SURFACE_CREATE_INFO: &Struct = &Struct::typed(
    "AndroidSurfaceCreateInfo",
    "ANDROID_SURFACE_CREATE_INFO",
    VK_KHR_ANDROID_SURFACE.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkAndroidSurfaceCreateFlagsKHR"),
        Struct::member("window", "*mut android::ANativeWindow"),
    ],
)
.extensions(&[VK_KHR_ANDROID_SURFACE]);
fn emit_android_surface(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_ANDROID_SURFACE.header_constants().emit(emitter);

    ANDROID_SURFACE_CREATE_FLAGS.emit(emitter);
    ANDROID_SURFACE_CREATE_INFO.emit(emitter);

    Command::new(
        "CreateAndroidSurface",
        &[
            ("instance", "VkInstance"),
            ("pCreateInfo", "*const VkAndroidSurfaceCreateInfoKHR"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pSurface", "*mut VkSurfaceKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_ANDROID_SURFACE)
    .emit(emitter);
}

pub const VK_EXT_METAL_SURFACE: &Extension = &Extension::ext("metal_surface", 1, 218);
const METAL_SURFACE_CREATE_FLAGS: &BitmaskType = &BitmaskType::new(
    "MetalSurfaceCreateFlags",
    "MetalSurfaceCreateFlagBits",
    "METAL_SURFACE_CREATE",
)
.extension(VK_EXT_METAL_SURFACE);
const METAL_SURFACE_CREATE_INFO: &Struct = &Struct::typed(
    "MetalSurfaceCreateInfo",
    "METAL_SURFACE_CREATE_INFO",
    VK_EXT_METAL_SURFACE.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkMetalSurfaceCreateFlagsEXT"),
        Struct::member("pLayer", "*const core::ffi::c_void"),
    ],
)
.extensions(&[VK_EXT_METAL_SURFACE]);
fn emit_metal_surface(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_EXT_METAL_SURFACE.header_constants().emit(emitter);

    METAL_SURFACE_CREATE_FLAGS.emit(emitter);
    METAL_SURFACE_CREATE_INFO.emit(emitter);

    Command::new(
        "CreateMetalSurface",
        &[
            ("instance", "VkInstance"),
            ("pCreateInfo", "*const VkMetalSurfaceCreateInfoEXT"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pSurface", "*mut VkSurfaceKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_EXT_METAL_SURFACE)
    .emit(emitter);
}

pub const VK_KHR_DISPLAY: &Extension = &Extension::khr("display", 23, 3);
const DISPLAY_MODE_CREATE_FLAGS: &BitmaskType = &BitmaskType::new(
    "DisplayModeCreateFlags",
    "DisplayModeCreateFlagBits",
    "DISPLAY_MODE_CREATE",
)
.extension(VK_KHR_DISPLAY);
const DISPLAY_PLANE_ALPHA_FLAGS: &BitmaskType = &BitmaskType::new(
    "DisplayPlaneAlphaFlags",
    "DisplayPlaneAlphaFlagBits",
    "DISPLAY_PLANE_ALPHA",
)
.extension(VK_KHR_DISPLAY);
const DISPLAY_SURFACE_CREATE_FLAGS: &BitmaskType = &BitmaskType::new(
    "DisplaySurfaceCreateFlags",
    "DisplaySurfaceCreateFlagBits",
    "DISPLAY_SURFACE_CREATE",
)
.extension(VK_KHR_DISPLAY);
const DISPLAY_MODE_CREATE_INFO: &Struct = &Struct::typed(
    "DisplayModeCreateInfo",
    "DISPLAY_MODE_CREATE_INFO",
    VK_KHR_DISPLAY.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkDisplayModeCreateFlagsKHR"),
        Struct::member("parameters", "VkDisplayModeParametersKHR"),
    ],
)
.extensions(&[VK_KHR_DISPLAY]);
const DISPLAY_SURFACE_CREATE_INFO: &Struct = &Struct::typed(
    "DisplaySurfaceCreateInfo",
    "DISPLAY_SURFACE_CREATE_INFO",
    VK_KHR_DISPLAY.ext_enum(1) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkDisplaySurfaceCreateFlagsKHR"),
        Struct::member("displayMode", "VkDisplayModeKHR"),
        Struct::member("planeIndex", "u32"),
        Struct::member("planeStackIndex", "u32"),
        Struct::member("transform", "VkSurfaceTransformFlagBitsKHR"),
        Struct::member("globalAlpha", "core::ffi::c_float"),
        Struct::member("alphaMode", "VkDisplayPlaneAlphaFlagBitsKHR"),
        Struct::member("imageExtent", "VkExtent2D"),
    ],
)
.extensions(&[VK_KHR_DISPLAY]);
const DISPLAY_MODE_PARAMETERS: &Struct = &Struct::new(
    "DisplayModeParameters",
    &[
        Struct::member("visibleRegion", "VkExtent2D"),
        Struct::member("refreshRate", "u32"),
    ],
)
.extensions(&[VK_KHR_DISPLAY]);
const DISPLAY_MODE_PROPERTIES: &Struct = &Struct::new(
    "DisplayModeProperties",
    &[
        Struct::member("displayMode", "VkDisplayModeKHR"),
        Struct::member("parameters", "VkDisplayModeParametersKHR"),
    ],
)
.extensions(&[VK_KHR_DISPLAY]);
const DISPLAY_PLANE_CAPABILITIES: &Struct = &Struct::new(
    "DisplayPlaneCapabilities",
    &[
        Struct::member("supportedAlpha", "VkDisplayPlaneAlphaFlagsKHR"),
        Struct::member("minSrcPosition", "VkOffset2D"),
        Struct::member("maxSrcPosition", "VkOffset2D"),
        Struct::member("minSrcExtent", "VkExtent2D"),
        Struct::member("maxSrcExtent", "VkExtent2D"),
        Struct::member("minDstPosition", "VkOffset2D"),
        Struct::member("maxDstPosition", "VkOffset2D"),
        Struct::member("minDstExtent", "VkExtent2D"),
        Struct::member("maxDstExtent", "VkExtent2D"),
    ],
)
.extensions(&[VK_KHR_DISPLAY]);
const DISPLAY_PLANE_PROPERTIES: &Struct = &Struct::new(
    "DisplayPlaneProperties",
    &[
        Struct::member("currentDisplay", "VkDisplayKHR"),
        Struct::member("currentStackIndex", "u32"),
    ],
)
.extensions(&[VK_KHR_DISPLAY]);
const DISPLAY_PROPERTIES: &Struct = &Struct::new(
    "DisplayProperties",
    &[
        Struct::member("display", "VkDisplayKHR"),
        Struct::member("displayName", "*const core::ffi::c_char"),
        Struct::member("physicalDimensions", "VkExtent2D"),
        Struct::member("physicalResolution", "VkExtent2D"),
        Struct::member("supportedTransforms", "VkSurfaceTransformFlagsKHR"),
        Struct::member("planeReorderPossible", "VkBool32"),
        Struct::member("persistentContent", "VkBool32"),
    ],
)
.extensions(&[VK_KHR_DISPLAY]);
fn emit_display(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_DISPLAY.header_constants().emit(emitter);

    DISPLAY_MODE_CREATE_FLAGS.emit(emitter);

    DISPLAY_PLANE_ALPHA_FLAGS.emit(emitter);
    DISPLAY_PLANE_ALPHA_FLAGS.entry("OPAQUE", 0).emit(emitter);
    DISPLAY_PLANE_ALPHA_FLAGS.entry("GLOBAL", 1).emit(emitter);
    DISPLAY_PLANE_ALPHA_FLAGS.entry("PER_PIXEL", 2).emit(emitter);
    DISPLAY_PLANE_ALPHA_FLAGS
        .entry("PER_PIXEL_PREMULTIPLIED", 3)
        .emit(emitter);

    DISPLAY_SURFACE_CREATE_FLAGS.emit(emitter);

    DISPLAY_MODE_CREATE_INFO.emit(emitter);
    DISPLAY_SURFACE_CREATE_INFO.emit(emitter);
    DISPLAY_MODE_PARAMETERS.emit(emitter);
    DISPLAY_MODE_PROPERTIES.emit(emitter);
    DISPLAY_PLANE_CAPABILITIES.emit(emitter);
    DISPLAY_PLANE_PROPERTIES.emit(emitter);
    DISPLAY_PROPERTIES.emit(emitter);

    Command::new(
        "GetPhysicalDeviceDisplayProperties",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("pPropertyCount", "*mut u32"),
            ("pProperties", "*mut VkDisplayPropertiesKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_DISPLAY)
    .emit(emitter);
    Command::new(
        "GetPhysicalDeviceDisplayPlaneProperties",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("pPropertyCount", "*mut u32"),
            ("pProperties", "*mut VkDisplayPlanePropertiesKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_DISPLAY)
    .emit(emitter);
    Command::new(
        "GetDisplayPlaneSupportedDisplays",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("planeIndex", "u32"),
            ("pDisplayCount", "*mut u32"),
            ("pDisplays", "*mut VkDisplayKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_DISPLAY)
    .emit(emitter);
    Command::new(
        "GetDisplayModeProperties",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("display", "VkDisplayKHR"),
            ("pPropertyCount", "*mut u32"),
            ("pProperties", "*mut VkDisplayModePropertiesKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_DISPLAY)
    .emit(emitter);
    Command::new(
        "CreateDisplayMode",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("display", "VkDisplayKHR"),
            ("pCreateInfo", "*const VkDisplayModeCreateInfoKHR"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pMode", "*mut VkDisplayModeKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_DISPLAY)
    .emit(emitter);
    Command::new(
        "GetDisplayPlaneCapabilities",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("mode", "VkDisplayModeKHR"),
            ("planeIndex", "u32"),
            ("pCapabilities", "*mut VkDisplayPlaneCapabilitiesKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_DISPLAY)
    .emit(emitter);
    Command::new(
        "CreateDisplayPlaneSurface",
        &[
            ("instance", "VkInstance"),
            ("pCreateInfo", "*const VkDisplaySurfaceCreateInfoKHR"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pSurface", "*mut VkSurfaceKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_DISPLAY)
    .emit(emitter);
}

pub const VK_KHR_SWAPCHAIN: &Extension = &Extension::khr("swapchain", 70, 2);
pub const SWAPCHAIN_CREATE_FLAGS: &BitmaskType =
    &BitmaskType::new("SwapchainCreateFlags", "SwapchainCreateFlagBits", "SWAPCHAIN_CREATE")
        .extension(VK_KHR_SWAPCHAIN);
const SWAPCHAIN_CREATE_INFO: &Struct = &Struct::typed(
    "SwapchainCreateInfo",
    "SWAPCHAIN_CREATE_INFO",
    VK_KHR_SWAPCHAIN.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkSwapchainCreateFlagsKHR"),
        Struct::member("surface", "VkSurfaceKHR"),
        Struct::member("minImageCount", "u32"),
        Struct::member("imageFormat", "VkFormat"),
        Struct::member("imageColorSpace", "VkColorSpaceKHR"),
        Struct::member("imageExtent", "VkExtent2D"),
        Struct::member("imageArrayLayers", "u32"),
        Struct::member("imageUsage", "VkImageUsageFlags"),
        Struct::member("imageSharingMode", "VkSharingMode"),
        Struct::member("queueFamilyIndexCount", "u32"),
        Struct::member("pQueueFamilyIndices", "*const u32"),
        Struct::member("preTransform", "VkSurfaceTransformFlagBitsKHR"),
        Struct::member("compositeAlpha", "VkCompositeAlphaFlagBitsKHR"),
        Struct::member("presentMode", "VkPresentModeKHR"),
        Struct::member("clipped", "VkBool32"),
        Struct::member("oldSwapchain", "Option<VkSwapchainKHR>"),
    ],
)
.extensions(&[VK_KHR_SWAPCHAIN]);
const PRESENT_INFO: &Struct = &Struct::typed(
    "PresentInfo",
    "PRESENT_INFO",
    VK_KHR_SWAPCHAIN.ext_enum(1) as _,
    StructUsage::Source,
    &[
        Struct::member("waitSemaphoreCount", "u32"),
        Struct::member("pWaitSemaphores", "*const VkSemaphore"),
        Struct::member("swapchainCount", "u32"),
        Struct::member("pSwapchains", "*const VkSwapchainKHR"),
        Struct::member("pImageIndices", "*const u32"),
        Struct::member("pResults", "*mut VkResult"),
    ],
)
.extensions(&[VK_KHR_SWAPCHAIN]);
fn emit_swapchain(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_SWAPCHAIN.header_constants().emit(emitter);

    RESULT.member("SUBOPTIMAL", 3).extension(VK_KHR_SWAPCHAIN).emit(emitter);
    ERROR
        .member("OUT_OF_DATE", 4)
        .neg()
        .extension(VK_KHR_SWAPCHAIN)
        .emit(emitter);
    IMAGE_LAYOUT
        .member("PRESENT_SRC", 2)
        .extension(VK_KHR_SWAPCHAIN)
        .emit(emitter);

    SWAPCHAIN_CREATE_FLAGS.emit(emitter);

    SWAPCHAIN_CREATE_INFO.emit(emitter);
    PRESENT_INFO.emit(emitter);

    Command::new(
        "CreateSwapchain",
        &[
            ("device", "VkDevice"),
            ("pCreateInfo", "*const VkSwapchainCreateInfoKHR"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pSwapchain", "*mut VkSwapchainKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_SWAPCHAIN)
    .emit(emitter);
    Command::new(
        "DestroySwapchain",
        &[
            ("device", "VkDevice"),
            ("swapchain", "VkSwapchainKHR"),
            ("pAllocator", "*const VkAllocationCallbacks"),
        ],
    )
    .static_callable()
    .extension(VK_KHR_SWAPCHAIN)
    .emit(emitter);
    Command::new(
        "GetSwapchainImages",
        &[
            ("device", "VkDevice"),
            ("swapchain", "VkSwapchainKHR"),
            ("pSwapchainImageCount", "*mut u32"),
            ("pSwapchainImages", "*mut VkImage"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_SWAPCHAIN)
    .emit(emitter);
    Command::new(
        "AcquireNextImage",
        &[
            ("device", "VkDevice"),
            ("swapchain", "VkSwapchainKHR"),
            ("timeout", "u64"),
            ("semaphore", "Option<VkSemaphore>"),
            ("fence", "Option<VkFence>"),
            ("pImageIndex", "*mut u32"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_SWAPCHAIN)
    .emit(emitter);
    Command::new(
        "QueuePresent",
        &[("queue", "VkQueue"), ("pPresentInfo", "*const VkPresentInfoKHR")],
    )
    .failable()
    .static_callable()
    .extension(VK_KHR_SWAPCHAIN)
    .emit(emitter);
}

pub const VK_EXT_DEBUG_REPORT: &Extension = &Extension::ext("debug_report", 10, 12);
const DEBUG_REPORT_FLAGS: &BitmaskType =
    &BitmaskType::new("DebugReportFlags", "DebugReportFlagBits", "DEBUG_REPORT").extension(VK_EXT_DEBUG_REPORT);
pub const DEBUG_REPORT_OBJECT_TYPE: &EnumType =
    &EnumType::new("DebugReportObjectType", "DEBUG_REPORT_OBJECT_TYPE").extension(VK_EXT_DEBUG_REPORT);
const DEBUG_REPORT_CALLBACK_CREATE_INFO: &Struct = &Struct::typed(
    "DebugReportCallbackCreateInfo",
    "DEBUG_REPORT_CALLBACK_CREATE_INFO",
    VK_EXT_DEBUG_REPORT.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkDebugReportFlagsEXT"),
        Struct::member("pfnCallback", "PFN_vkDebugReportCallbackEXT"),
        Struct::member("pUserData", "*mut core::ffi::c_void"),
    ],
)
.extensions(&[VK_EXT_DEBUG_REPORT]);
fn emit_debug_report(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_EXT_DEBUG_REPORT.header_constants().emit(emitter);

    Enum::extending_error(&const { [
        Enum::member("VALIDATION_FAILED", VK_EXT_DEBUG_REPORT.ext_enum(1) as _).extension(VK_EXT_DEBUG_REPORT)
    ] })
    .emit(emitter);

    DEBUG_REPORT_FLAGS.emit(emitter);
    DEBUG_REPORT_FLAGS.entry("INFORMATION", 0).emit(emitter);
    DEBUG_REPORT_FLAGS.entry("WARNING", 1).emit(emitter);
    DEBUG_REPORT_FLAGS.entry("PERFORMANCE_WARNING", 2).emit(emitter);
    DEBUG_REPORT_FLAGS.entry("ERROR", 3).emit(emitter);
    DEBUG_REPORT_FLAGS.entry("DEBUG", 4).emit(emitter);

    DEBUG_REPORT_OBJECT_TYPE.emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("UNKNOWN", 0)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("INSTANCE", 1)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("PHYSICAL_DEVICE", 2)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("DEVICE", 3)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("QUEUE", 4)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("SEMAPHORE", 5)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("COMMAND_BUFFER", 6)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("FENCE", 7)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("DEVICE_MEMORY", 8)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("BUFFER", 9)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("IMAGE", 10)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("EVENT", 11)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("QUERY_POOL", 12)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("BUFFER_VIEW", 13)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("IMAGE_VIEW", 14)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("SHADER_MODULE", 15)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("PIPELINE_CACHE", 16)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("PIPELINE_LAYOUT", 17)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("RENDER_PASS", 18)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("PIPELINE", 19)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("DESCRIPTOR_SET_LAYOUT", 20)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("SAMPLER", 21)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("DESCRIPTOR_POOL", 22)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("DESCRIPTOR_SET", 23)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("FRAMEBUFFER", 24)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("COMMAND_POOL", 25)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("SURFACE_KHR", 26)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("SWAPCHAIN_KHR", 27)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("DEBUG_REPORT_CALLBACK_EXT", 28)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("DISPLAY_KHR", 29)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("DISPLAY_MODE_KHR", 30)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("OBJECT_TABLE_NVX", 31)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("INDIRECT_COMMANDS_LAYOUT_NVX", 32)
        .override_extension_number(0)
        .emit(emitter);
    DEBUG_REPORT_OBJECT_TYPE
        .member("VALIDATION_CACHE_EXT", 33)
        .override_extension_number(0)
        .emit(emitter);

    DEBUG_REPORT_CALLBACK_CREATE_INFO.emit(emitter);

    Command::new(
        "CreateDebugReportCallback",
        &const {
            [
                ("instance", "VkInstance"),
                ("pCreateInfo", "*const VkDebugReportCallbackCreateInfoEXT"),
                ("pAllocator", "*const VkAllocationCallbacks"),
                ("pCallback", "*mut VkDebugReportCallbackEXT"),
            ]
        },
    )
    .failable()
    .extension(VK_EXT_DEBUG_REPORT)
    .emit(emitter);
    Command::new(
        "DestroyDebugReportCallback",
        &const {
            [
                ("instance", "VkInstance"),
                ("callback", "VkDebugReportCallbackEXT"),
                ("pAllocator", "*const VkAllocationCallbacks"),
            ]
        },
    )
    .extension(VK_EXT_DEBUG_REPORT)
    .emit(emitter);
    Command::new(
        "DebugReportMessage",
        &const {
            [
                ("instance", "VkInstance"),
                ("flags", "VkDebugReportFlagsEXT"),
                ("objectType", "VkDebugReportObjectTypeEXT"),
                ("object", "u64"),
                ("location", "usize"),
                ("messageCode", "i32"),
                ("pLayerPrefix", "*const core::ffi::c_char"),
                ("pMessage", "*const core::ffi::c_char"),
            ]
        },
    )
    .extension(VK_EXT_DEBUG_REPORT)
    .emit(emitter);
}

pub const VK_EXT_DEBUG_UTILS: &Extension = &Extension::ext("debug_utils", 2, 129);
const DEBUG_UTILS_MESSAGE_SEVERITY_FLAGS: &BitmaskType = &BitmaskType::new(
    "DebugUtilsMessageSeverityFlags",
    "DebugUtilsMessageSeverityFlagBits",
    "DEBUG_UTILS_MESSAGE_SEVERITY",
)
.extension(VK_EXT_DEBUG_UTILS);
const DEBUG_UTILS_MESSAGE_TYPE_FLAGS: &BitmaskType = &BitmaskType::new(
    "DebugUtilsMessageTypeFlags",
    "DebugUtilsMessageTypeFlagBits",
    "DEBUG_UTILS_MESSAGE_TYPE",
)
.extension(VK_EXT_DEBUG_UTILS);
const DEBUG_UTILS_MESSENGER_CALLBACK_DATA_FLAGS: &BitmaskType = &BitmaskType::new(
    "DebugUtilsMessengerCallbackDataFlags",
    "DebugUtilsMessengerCallbackDataFlagBits",
    "DEBUG_UTILS_MESSENGER_CALLBACK_DATA",
)
.extension(VK_EXT_DEBUG_UTILS);
const DEBUG_UTILS_MESSENGER_CREATE_FLAGS: &BitmaskType = &BitmaskType::new(
    "DebugUtilsMessengerCreateFlags",
    "DebugUtilsMessengerCreateFlagBits",
    "DEBUG_UTILS_MESSENGER_CREATE",
)
.extension(VK_EXT_DEBUG_UTILS);
const DEBUG_UTILS_OBJECT_NAME_INFO: &Struct = &Struct::typed(
    "DebugUtilsObjectNameInfo",
    "DEBUG_UTILS_OBJECT_NAME_INFO",
    VK_EXT_DEBUG_UTILS.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("objectType", "VkObjectType"),
        Struct::member("objectHandle", "u64"),
        Struct::member("pObjectName", "*const core::ffi::c_char"),
    ],
)
.extensions(&[VK_EXT_DEBUG_UTILS]);
const DEBUG_UTILS_OBJECT_TAG_INFO: &Struct = &Struct::typed(
    "DebugUtilsObjectTagInfo",
    "DEBUG_UTILS_OBJECT_TAG_INFO",
    VK_EXT_DEBUG_UTILS.ext_enum(1) as _,
    StructUsage::Source,
    &[
        Struct::member("objectType", "VkObjectType"),
        Struct::member("objectHandle", "u64"),
        Struct::member("tagName", "u64"),
        Struct::member("tagSize", "u64"),
        Struct::member("pTag", "*const core::ffi::c_void"),
    ],
)
.extensions(&[VK_EXT_DEBUG_UTILS]);
const DEBUG_UTILS_LABEL: &Struct = &Struct::typed(
    "DebugUtilsLabel",
    "DEBUG_UTILS_LABEL",
    VK_EXT_DEBUG_UTILS.ext_enum(2) as _,
    StructUsage::Source,
    &[
        Struct::member("pLabelName", "*const core::ffi::c_char"),
        Struct::member("pColor", "[core::ffi::c_float; 4]"),
    ],
)
.extensions(&[VK_EXT_DEBUG_UTILS]);
const DEBUG_UTILS_MESSENGER_CALLBACK_DATA: &Struct = &Struct::typed(
    "DebugUtilsMessengerCallbackData",
    "DEBUG_UTILS_MESSENGER_CALLBACK_DATA",
    VK_EXT_DEBUG_UTILS.ext_enum(3) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkDebugUtilsMessengerCallbackDataFlagsEXT"),
        Struct::member("pMessageIdName", "*const core::ffi::c_char"),
        Struct::member("messageIdNumber", "i32"),
        Struct::member("pMessage", "*const core::ffi::c_char"),
        Struct::member("queueLabelCount", "u32"),
        Struct::member("pQueueLabels", "*const VkDebugUtilsLabelEXT"),
        Struct::member("cmdBufLabelCount", "u32"),
        Struct::member("pCmdBufLabels", "*const VkDebugUtilsLabelEXT"),
        Struct::member("objectCount", "u32"),
        Struct::member("pObjects", "*const VkDebugUtilsObjectNameInfoEXT"),
    ],
)
.extensions(&[VK_EXT_DEBUG_UTILS]);
const DEBUG_UTILS_MESSENGER_CREATE_INFO: &Struct = &Struct::typed(
    "DebugUtilsMessengerCreateInfo",
    "DEBUG_UTILS_MESSENGER_CREATE_INFO",
    VK_EXT_DEBUG_UTILS.ext_enum(4) as _,
    StructUsage::Source,
    &[
        Struct::member("flags", "VkDebugUtilsMessengerCreateFlagsEXT"),
        Struct::member("messageSeverity", "VkDebugUtilsMessageSeverityFlagsEXT"),
        Struct::member("messageType", "VkDebugUtilsMessageTypeFlagsEXT"),
        Struct::member("pfnUserCallback", "PFN_vkDebugUtilsMessengerCallbackEXT"),
        Struct::member("pUserData", "*mut core::ffi::c_void"),
    ],
)
.extensions(&[VK_EXT_DEBUG_UTILS]);
fn emit_debug_utils(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_EXT_DEBUG_UTILS.header_constants().emit(emitter);

    DEBUG_UTILS_MESSAGE_SEVERITY_FLAGS.emit(emitter);
    DEBUG_UTILS_MESSAGE_SEVERITY_FLAGS.entry("VERBOSE", 0).emit(emitter);
    DEBUG_UTILS_MESSAGE_SEVERITY_FLAGS.entry("INFO", 4).emit(emitter);
    DEBUG_UTILS_MESSAGE_SEVERITY_FLAGS.entry("WARNING", 8).emit(emitter);
    DEBUG_UTILS_MESSAGE_SEVERITY_FLAGS.entry("ERROR", 12).emit(emitter);

    DEBUG_UTILS_MESSAGE_TYPE_FLAGS.emit(emitter);
    DEBUG_UTILS_MESSAGE_TYPE_FLAGS.entry("GENERAL", 0).emit(emitter);
    DEBUG_UTILS_MESSAGE_TYPE_FLAGS.entry("VALIDATION", 1).emit(emitter);
    DEBUG_UTILS_MESSAGE_TYPE_FLAGS.entry("PERFORMANCE", 2).emit(emitter);

    DEBUG_UTILS_MESSENGER_CALLBACK_DATA_FLAGS.emit(emitter);
    DEBUG_UTILS_MESSENGER_CREATE_FLAGS.emit(emitter);

    DEBUG_UTILS_OBJECT_NAME_INFO.emit(emitter);
    DEBUG_UTILS_OBJECT_TAG_INFO.emit(emitter);
    DEBUG_UTILS_LABEL.emit(emitter);
    DEBUG_UTILS_MESSENGER_CALLBACK_DATA.emit(emitter);
    DEBUG_UTILS_MESSENGER_CREATE_INFO.emit(emitter);

    Command::new(
        "SetDebugUtilsObjectTag",
        &[
            ("device", "VkDevice"),
            ("pTagInfo", "*const VkDebugUtilsObjectTagInfoEXT"),
        ],
    )
    .failable()
    .extension(VK_EXT_DEBUG_UTILS)
    .emit(emitter);
    Command::new(
        "QueueBeginDebugUtilsLabel",
        &[("queue", "VkQueue"), ("pLabelInfo", "*const VkDebugUtilsLabelEXT")],
    )
    .extension(VK_EXT_DEBUG_UTILS)
    .emit(emitter);
    Command::new("QueueEndDebugUtilsLabel", &[("queue", "VkQueue")])
        .extension(VK_EXT_DEBUG_UTILS)
        .emit(emitter);
    Command::new(
        "QueueInsertDebugUtilsLabel",
        &[("queue", "VkQueue"), ("pLabelInfo", "*const VkDebugUtilsLabelEXT")],
    )
    .extension(VK_EXT_DEBUG_UTILS)
    .emit(emitter);
    Command::new(
        "CreateDebugUtilsMessenger",
        &[
            ("instance", "VkInstance"),
            ("pCreateInfo", "*const VkDebugUtilsMessengerCreateInfoEXT"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pDebugUtilsMessenger", "*mut VkDebugUtilsMessengerEXT"),
        ],
    )
    .failable()
    .extension(VK_EXT_DEBUG_UTILS)
    .emit(emitter);
    Command::new(
        "DestroyDebugUtilsMessenger",
        &[
            ("instance", "VkInstance"),
            ("debugUtilsMessenger", "VkDebugUtilsMessengerEXT"),
            ("pAllocator", "*const VkAllocationCallbacks"),
        ],
    )
    .extension(VK_EXT_DEBUG_UTILS)
    .emit(emitter);
    Command::new(
        "SubmitDebugUtilsMessage",
        &[
            ("instance", "VkInstance"),
            ("messageSeverity", "VkDebugUtilsMessageSeverityFlagBitsEXT"),
            ("messageTypes", "VkDebugUtilsMessageTypeFlagsEXT"),
            ("pCallbackData", "*const VkDebugUtilsMessengerCallbackDataEXT"),
        ],
    )
    .extension(VK_EXT_DEBUG_UTILS)
    .emit(emitter);
    Command::new(
        "SetDebugUtilsObjectName",
        &[
            ("device", "VkDevice"),
            ("pNameInfo", "*const VkDebugUtilsObjectNameInfoEXT"),
        ],
    )
    .failable()
    .extension(VK_EXT_DEBUG_UTILS)
    .emit(emitter);
    Command::inst("BeginDebugUtilsLabel", &[("pLabelInfo", "*const VkDebugUtilsLabelEXT")])
        .extension(VK_EXT_DEBUG_UTILS)
        .emit(emitter);
    Command::inst("EndDebugUtilsLabel", &[])
        .extension(VK_EXT_DEBUG_UTILS)
        .emit(emitter);
    Command::inst(
        "InsertDebugUtilsLabel",
        &[("pLabelInfo", "*const VkDebugUtilsLabelEXT")],
    )
    .extension(VK_EXT_DEBUG_UTILS)
    .emit(emitter);
}

pub const VK_KHR_GET_SURFACE_CAPABILITIES2: &Extension = &Extension::khr("get_surface_capabilities2", 1, 120);
pub const PHYSICAL_DEVICE_SURFACE_INFO2: &Struct = &Struct::typed(
    "PhysicalDeviceSurfaceInfo2",
    "PHYSICAL_DEVICE_SURFACE_INFO_2",
    VK_KHR_GET_SURFACE_CAPABILITIES2.ext_enum(0) as _,
    StructUsage::Source,
    &[Struct::member("surface", "VkSurfaceKHR")],
)
.extensions(&[VK_KHR_GET_SURFACE_CAPABILITIES2]);
pub const SURFACE_CAPABILITIES2: &Struct = &Struct::typed(
    "SurfaceCapabilities2",
    "SURFACE_CAPABILITIES_2",
    VK_KHR_GET_SURFACE_CAPABILITIES2.ext_enum(1) as _,
    StructUsage::Sink,
    &[Struct::member("surfaceCapabilities", "VkSurfaceCapabilitiesKHR")],
)
.extensions(&[VK_KHR_GET_SURFACE_CAPABILITIES2]);
pub const SURFACE_FORMAT2: &Struct = &Struct::typed(
    "SurfaceFormat2",
    "SURFACE_FORMAT_2",
    VK_KHR_GET_SURFACE_CAPABILITIES2.ext_enum(2) as _,
    StructUsage::Sink,
    &[Struct::member("surfaceFormat", "VkSurfaceFormatKHR")],
)
.extensions(&[VK_KHR_GET_SURFACE_CAPABILITIES2]);
pub fn emit_get_surface_capabilities2(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_GET_SURFACE_CAPABILITIES2.header_constants().emit(emitter);

    PHYSICAL_DEVICE_SURFACE_INFO2.emit(emitter);
    SURFACE_CAPABILITIES2.emit(emitter);
    SURFACE_FORMAT2.emit(emitter);

    Command::new(
        "GetPhysicalDeviceSurfaceCapabilities2",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("pSurfaceInfo", "*const VkPhysicalDeviceSurfaceInfo2KHR"),
            ("pSurfaceCapabilities", "*mut VkSurfaceCapabilities2KHR"),
        ],
    )
    .failable()
    .extension(VK_KHR_GET_SURFACE_CAPABILITIES2)
    .emit(emitter);
    Command::new(
        "GetPhysicalDeviceSurfaceFormats2",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("pSurfaceInfo", "*const VkPhysicalDeviceSurfaceInfo2KHR"),
            ("pSurfaceFormatsCount", "*mut u32"),
            ("pSurfaceFormats", "*mut VkSurfaceFormat2KHR"),
        ],
    )
    .failable()
    .extension(VK_KHR_GET_SURFACE_CAPABILITIES2)
    .emit(emitter);
}

pub const VK_KHR_PORTABILITY_ENUMERATION: &Extension = &Extension::khr("portability_enumeration", 1, 395);
pub fn emit_portability_enumeration(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_PORTABILITY_ENUMERATION.header_constants().emit(emitter);

    INSTANCE_CREATE_FLAGS
        .entry("ENUMERATE_PORTABILITY", 0)
        .extension(VK_KHR_PORTABILITY_ENUMERATION)
        .emit(emitter);
}

pub const VK_KHR_WIN32_KEYED_MUTEX: &Extension = &Extension::khr("win32_keyed_mutex", 1, 76);
pub const WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO: &Struct = &Struct::typed(
    "Win32KeyedMutexAcquireReleaseInfo",
    "WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO",
    VK_KHR_WIN32_KEYED_MUTEX.ext_enum(0) as _,
    StructUsage::Source,
    &[
        Struct::member("acquireCount", "u32"),
        Struct::member("pAcquireSyncs", "*const VkDeviceMemory"),
        Struct::member("pAcquireKeys", "*const u64"),
        Struct::member("pAcquireTimeouts", "*const u32"),
        Struct::member("releaseCount", "u32"),
        Struct::member("pReleaseSyncs", "*const VkDeviceMemory"),
        Struct::member("pReleaseKeys", "*const u64"),
    ],
)
.extensions(&[VK_KHR_WIN32_KEYED_MUTEX]);
pub fn emit_win32_keyed_mutex(emitter: &mut (impl RustCodeEmitter + ?Sized)) {
    VK_KHR_WIN32_KEYED_MUTEX.header_constants().emit(emitter);

    WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO.emit(emitter);
}

pub const ELEMENTS: &[Element] = &[
    // VK_EXT_debug_report
    Object::new(
        "VkDebugReportCallbackEXT",
        "DEBUG_REPORT_CALLBACK_EXT",
        VK_EXT_DEBUG_REPORT.ext_enum(0),
    )
    .extension(VK_EXT_DEBUG_REPORT)
    .into_element(),
    FuncPointer::new(
        "DebugReportCallback",
        &[
            ("flags", "VkDebugReportFlagsEXT"),
            ("objectType", "VkDebugReportObjectTypeEXT"),
            ("object", "u64"),
            ("location", "usize"),
            ("messageCode", "i32"),
            ("pLayerPrefix", "*const core::ffi::c_char"),
            ("pMessage", "*const core::ffi::c_char"),
            ("pUserData", "*mut core::ffi::c_void"),
        ],
    )
    .returns("VkBool32")
    .extension(VK_EXT_DEBUG_REPORT)
    .into_element(),
    // VK_EXT_debug_utils
    Object::new(
        "VkDebugUtilsMessengerEXT",
        "DEBUG_UTILS_MESSENGER_EXT",
        VK_EXT_DEBUG_UTILS.ext_enum(0),
    )
    .extension(VK_EXT_DEBUG_UTILS)
    .into_element(),
    FuncPointer::new(
        "DebugUtilsMessengerCallback",
        &[
            ("messageSeverity", "VkDebugUtilsMessageSeverityFlagBitsEXT"),
            ("messageTypes", "VkDebugUtilsMessageTypeFlagsEXT"),
            ("pCallbackData", "*const VkDebugUtilsMessengerCallbackDataEXT"),
            ("pUserData", "*mut core::ffi::c_void"),
        ],
    )
    .returns("VkBool32")
    .extension(VK_EXT_DEBUG_UTILS)
    .into_element(),
    // VK_KHR_surface
    Object::new("VkSurfaceKHR", "SURFACE_KHR", VK_KHR_SURFACE.ext_enum(0))
        .extension(VK_KHR_SURFACE)
        .into_element(),
    // VK_KHR_swapchain
    Object::new("VkSwapchainKHR", "SWAPCHAIN_KHR", VK_KHR_SWAPCHAIN.ext_enum(0))
        .extension(VK_KHR_SWAPCHAIN)
        .into_element(),
    // VK_KHR_display
    Object::new("VkDisplayKHR", "DISPLAY_KHR", VK_KHR_DISPLAY.ext_enum(0))
        .extension(VK_KHR_DISPLAY)
        .into_element(),
    Object::new("VkDisplayModeKHR", "DISPLAY_MODE_KHR", VK_KHR_DISPLAY.ext_enum(1))
        .extension(VK_KHR_DISPLAY)
        .into_element(),
    // VK_EXT_blend_operation_advanced
    VK_EXT_BLEND_OPERATION_ADVANCED.header_constants().into_element(),
    Enum::extending(
        "BlendOp",
        "BLEND_OP",
        &[
            Enum::member("ZERO", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(0) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("SRC", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(1) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("DST", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(2) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("SRC_OVER", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(3) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("DST_OVER", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(4) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("SRC_IN", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(5) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("DST_IN", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(6) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("SRC_OUT", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(7) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("DST_OUT", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(8) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("SRC_ATOP", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(9) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("DST_ATOP", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(10) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("XOR", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(11) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("MULTIPLY", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(12) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("SCREEN", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(13) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("OVERLAY", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(14) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("DARKEN", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(15) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("LIGHTEN", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(16) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("COLORDODGE", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(17) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("COLORBURN", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(18) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("HARDLIGHT", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(19) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("SOFTLIGHT", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(20) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("DIFFERENCE", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(21) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("EXCLUSION", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(22) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("INVERT", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(23) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("INVERT_RGB", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(24) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("LINEARDODGE", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(25) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("LINEARBURN", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(26) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("VIVIDLIGHT", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(27) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("LINEARLIGHT", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(28) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("PINLIGHT", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(29) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("HARDMIX", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(30) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("HSL_HUE", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(31) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("HSL_SATURATION", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(32) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("HSL_COLOR", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(33) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("HSL_LUMINOSITY", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(34) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("PLUS", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(35) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("PLUS_CLAMPED", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(36) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("PLUS_CLAMPED_ALHPA", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(37) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("PLUS_DARKER", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(38) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("MINUS", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(39) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("MINUS_CLAMPED", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(40) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("CONTRAST", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(41) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("INVERT_OVG", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(42) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("RED", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(43) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("GREEN", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(44) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("BLUE", VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(45) as _)
                .extension(VK_EXT_BLEND_OPERATION_ADVANCED),
        ],
    )
    .into_element(),
    Enum::new(
        "BlendOverlap",
        "BLEND_OVERLAP",
        &[
            Enum::member("UNCORRELATED", 0).extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("DISJOINT", 1).extension(VK_EXT_BLEND_OPERATION_ADVANCED),
            Enum::member("CONJOINT", 2).extension(VK_EXT_BLEND_OPERATION_ADVANCED),
        ],
    )
    .extension(VK_EXT_BLEND_OPERATION_ADVANCED)
    .into_element(),
    Struct::typed(
        "PhysicalDeviceBlendOperationAdvanccedFeatures",
        "PHYSICAL_DEVICE_BLEND_OPERATION_ADVANCED_FEATURES",
        VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(0) as _,
        StructUsage::Both,
        &[Struct::member("advancedBlendCoherentOperations", "VkBool32")],
    )
    .extensions(&[VK_EXT_BLEND_OPERATION_ADVANCED])
    .into_element(),
    Struct::typed(
        "PhysicalDeviceBlendOperationAdvancedProperties",
        "PHYSICAL_DEVICE_BLEND_OPERATION_ADVANCED_PROPERTIES",
        VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(1) as _,
        StructUsage::Sink,
        &[
            Struct::member("advancedBlendMaxColorAttachments", "u32"),
            Struct::member("advancedBlendIndependentBlend", "VkBool32"),
            Struct::member("advancedBlendNonPremultipliedSrcColor", "VkBool32"),
            Struct::member("advancedBlendNonPremultipliedDstColor", "VkBool32"),
            Struct::member("advancedBlendCorrelatedOverlap", "VkBool32"),
            Struct::member("advancedBlendAllOperations", "VkBool32"),
        ],
    )
    .extensions(&[VK_EXT_BLEND_OPERATION_ADVANCED])
    .into_element(),
    Struct::typed(
        "PipelineColorBlendAdvancedStateCreateInfo",
        "PIPELINE_COLOR_BLEND_ADVANCED_STATE_CREATE_INFO",
        VK_EXT_BLEND_OPERATION_ADVANCED.ext_enum(2) as _,
        StructUsage::Source,
        &[
            Struct::member("srcPremultiplied", "VkBool32"),
            Struct::member("dstPremultiplied", "VkBool32"),
            Struct::member("blendOverlap", "VkBlendOverlapEXT"),
        ],
    )
    .extensions(&[VK_EXT_BLEND_OPERATION_ADVANCED])
    .into_element(),
    // VK_EXT_validation_cache
    VK_EXT_VALIDATION_CACHE.header_constants().into_element(),
    Bitmask::new(
        "ValidationCacheCreateFlags",
        "ValidationCacheCreateFlagBits",
        "VALIDATION_CACHE_CREATE_FLAGS",
        &[],
    )
    .extension(VK_EXT_VALIDATION_CACHE)
    .into_element(),
    Object::new(
        "VkValidationCacheEXT",
        "VALIDATION_CACHE_EXT",
        VK_EXT_VALIDATION_CACHE.ext_enum(0) as _,
    )
    .extension(VK_EXT_VALIDATION_CACHE)
    .into_element(),
    Enum::new(
        "ValidationCacheHeaderVersion",
        "VALIDATION_CACHE_HEADER_VERSION",
        &[Enum::member("ONE", 1).extension(VK_EXT_VALIDATION_CACHE)],
    )
    .extension(VK_EXT_VALIDATION_CACHE)
    .into_element(),
    Struct::typed(
        "ValidationCacheCreateInfo",
        "VALIDATION_CACHE_CREATE_INFO",
        VK_EXT_VALIDATION_CACHE.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("flags", "VkValidationCacheCreateFlagsEXT"),
            Struct::member("initialDataSize", "usize"),
            Struct::member("pInitialData", "*const core::ffi::c_void"),
        ],
    )
    .extensions(&[VK_EXT_VALIDATION_CACHE])
    .into_element(),
    Struct::typed(
        "ShaderModuleValidationcacheCreateInfo",
        "SHADER_MODULE_VALIDATION_CACHE_CREATE_INFO",
        VK_EXT_VALIDATION_CACHE.ext_enum(1) as _,
        StructUsage::Source,
        &[Struct::member("validationCache", "VkValidationCacheEXT")],
    )
    .extensions(&[VK_EXT_VALIDATION_CACHE])
    .into_element(),
    Command::new(
        "CreateValidationCache",
        &[
            ("device", "VkDevice"),
            ("pCreateInfo", "*const VkValidationCacheCreateInfoEXT"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pValidationCache", "*mut VkValidationCacheEXT"),
        ],
    )
    .failable()
    .extension(VK_EXT_VALIDATION_CACHE)
    .into_element(),
    Command::new(
        "DestroyValidationCache",
        &[
            ("device", "VkDevice"),
            ("validationCache", "VkValidationCacheEXT"),
            ("pAllocator", "*const VkAllocationCallbacks"),
        ],
    )
    .extension(VK_EXT_VALIDATION_CACHE)
    .into_element(),
    Command::new(
        "GetValidationCacheData",
        &[
            ("device", "VkDevice"),
            ("validationCache", "VkValidationCacheEXT"),
            ("pDataSize", "*mut usize"),
            ("pData", "*mut core::ffi::c_void"),
        ],
    )
    .failable()
    .extension(VK_EXT_VALIDATION_CACHE)
    .into_element(),
    Command::new(
        "MergeValidationCaches",
        &[
            ("device", "VkDevice"),
            ("dstCache", "VkValidationCacheEXT"),
            ("srcCacheCount", "u32"),
            ("pSrcCaches", "*const VkValidationCacheEXT"),
        ],
    )
    .failable()
    .extension(VK_EXT_VALIDATION_CACHE)
    .into_element(),
    // VK_EXT_validation_flags
    VK_EXT_VALIDATION_FLAGS.header_constants().into_element(),
    Enum::new(
        "ValidationCheck",
        "VALIDATION_CHECK",
        &[
            Enum::member("ALL", 0).extension(VK_EXT_VALIDATION_FLAGS),
            Enum::member("SHADERS", 1).extension(VK_EXT_VALIDATION_FLAGS),
        ],
    )
    .extension(VK_EXT_VALIDATION_FLAGS)
    .into_element(),
    Struct::typed(
        "ValidationFlags",
        "VALIDATION_FLAGS",
        VK_EXT_VALIDATION_FLAGS.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("disabledValidationCheckCount", "u32"),
            Struct::member("pDisabledValidationChecks", "*mut VkValidationCheckEXT"),
        ],
    )
    .extensions(&[VK_EXT_VALIDATION_FLAGS])
    .into_element(),
    // VK_EXT_acquire_drm_display
    VK_EXT_ACQUIRE_DRM_DISPLAY.header_constants().into_element(),
    Command::new(
        "AcquireDrmDisplay",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("drmFd", "i32"),
            ("display", "VkDisplayKHR"),
        ],
    )
    .failable()
    .extension(VK_EXT_ACQUIRE_DRM_DISPLAY)
    .into_element(),
    Command::new(
        "GetDrmDisplay",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("drmFd", "i32"),
            ("connectorId", "u32"),
            ("pDisplay", "*mut VkDisplayKHR"),
        ],
    )
    .failable()
    .extension(VK_EXT_ACQUIRE_DRM_DISPLAY)
    .into_element(),
    // VK_EXT_acquire_xlib_display
    VK_EXT_ACQUIRE_XLIB_DISPLAY.header_constants().into_element(),
    Command::new(
        "AcquireXlibDisplay",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("dpy", "*mut x11::xlib::Display"),
            ("display", "VkDisplayKHR"),
        ],
    )
    .failable()
    .extension(VK_EXT_ACQUIRE_XLIB_DISPLAY)
    .into_element(),
    Command::new(
        "GetRandROutputDisplay",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("dpy", "*mut x11::xlib::Display"),
            ("rrOutput", "x11::xrandr::RROutput"),
            ("pDisplay", "*mut VkDisplayKHR"),
        ],
    )
    .failable()
    .extension(VK_EXT_ACQUIRE_XLIB_DISPLAY)
    .into_element(),
    // VK_NV_acquire_winrt_display
    VK_NV_ACQUIRE_WINRT_DISPLAY.header_constants().into_element(),
    Command::new(
        "AcquireWinrtDisplay",
        &[("physicalDevice", "VkPhysicalDevice"), ("display", "VkDisplayKHR")],
    )
    .failable()
    .extension(VK_NV_ACQUIRE_WINRT_DISPLAY)
    .into_element(),
    Command::new(
        "GetWinrtDisplay",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("deviceRelativeId", "u32"),
            ("pDisplay", "*mut VkDisplayKHR"),
        ],
    )
    .failable()
    .extension(VK_NV_ACQUIRE_WINRT_DISPLAY)
    .into_element(),
    // VK_AMD_buffer_marker
    VK_AMD_BUFFER_MARKER.header_constants().into_element(),
    Command::inst(
        "WriteBufferMarker",
        &[
            ("pipelineStage", "VkPipelineStageFlags"),
            ("dstBuffer", "VkBuffer"),
            ("dstOffset", "VkDeviceSize"),
            ("marker", "u32"),
        ],
    )
    .extension(VK_AMD_BUFFER_MARKER)
    .into_element(),
    // VK_EXT_layer_settings
    VK_EXT_LAYER_SETTINGS.header_constants().into_element(),
    Enum::new(
        "LayerSettingType",
        "LAYER_SETTING_TYPE",
        &[
            Enum::member("BOOL32", 0).extension(VK_EXT_LAYER_SETTINGS),
            Enum::member("INT32", 1).extension(VK_EXT_LAYER_SETTINGS),
            Enum::member("INT64", 2).extension(VK_EXT_LAYER_SETTINGS),
            Enum::member("UINT32", 3).extension(VK_EXT_LAYER_SETTINGS),
            Enum::member("UINT64", 4).extension(VK_EXT_LAYER_SETTINGS),
            Enum::member("FLOAT32", 5).extension(VK_EXT_LAYER_SETTINGS),
            Enum::member("FLOAT64", 6).extension(VK_EXT_LAYER_SETTINGS),
            Enum::member("STRING", 7).extension(VK_EXT_LAYER_SETTINGS),
        ],
    )
    .extension(VK_EXT_LAYER_SETTINGS)
    .into_element(),
    Struct::new(
        "LayerSetting",
        &[
            Struct::member("pLayerName", "*const core::ffi::c_char"),
            Struct::member("pSettingName", "*const core::ffi::c_char"),
            Struct::member("r#type", "VkLayerSettingTypeEXT"),
            Struct::member("valueCount", "u32"),
            Struct::member("pValues", "*const core::ffi::c_void"),
        ],
    )
    .extensions(&[VK_EXT_LAYER_SETTINGS])
    .into_element(),
    Struct::typed(
        "LayerSettingsCreateInfo",
        "LAYER_SETTINGS_CREATE_INFO",
        VK_EXT_LAYER_SETTINGS.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("settingCount", "u32"),
            Struct::member("pSettings", "*const VkLayerSettingEXT"),
        ],
    )
    .extensions(&[VK_EXT_LAYER_SETTINGS])
    .into_element(),
    // VK_EXT_descriptor_buffer
    VK_EXT_DESCRIPTOR_BUFFER.header_constants().into_element(),
    Struct::typed(
        "PhysicalDeviceDescriptorBufferProperties",
        "PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_PROPERTIES",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(0) as _,
        StructUsage::Sink,
        &[
            Struct::member("combinedImageSamplerDescriptorSingleArray", "VkBool32"),
            Struct::member("bufferlessPushDescriptors", "VkBool32"),
            Struct::member("allowSamplerImageViewPostSubmitCreation", "VkBool32"),
            Struct::member("descriptorBufferOffsetAlignment", "VkDeviceSize"),
            Struct::member("maxDescriptorBufferBindings", "u32"),
            Struct::member("maxResourceDescriptorBufferBindings", "u32"),
            Struct::member("maxSamplerDescriptorBufferBindings", "u32"),
            Struct::member("maxEmbeddedImmutableSamplerBindings", "u32"),
            Struct::member("maxEmbeddedImmutableSamplers", "u32"),
            Struct::member("bufferCaptureReplayDescriptorDataSize", "usize"),
            Struct::member("imageCaptureReplayDescriptorDataSize", "usize"),
            Struct::member("imageViewCaptureReplayDescriptorDataSize", "usize"),
            Struct::member("samplerCaptureReplayDescriptorDataSize", "usize"),
            Struct::member("accelerationStructureCaptureReplayDescriptorDataSize", "usize"),
            Struct::member("samplerDescriptorSize", "usize"),
            Struct::member("combinedImageSamplerDescriptorSize", "usize"),
            Struct::member("sampledImageDescriptorSize", "usize"),
            Struct::member("storageImageDescriptorSize", "usize"),
            Struct::member("uniformTexelBufferDescriptorSize", "usize"),
            Struct::member("robustUniformTexelBufferDescriptorSize", "usize"),
            Struct::member("storageTexelBufferDescriptorSize", "usize"),
            Struct::member("robustStorageTexelBufferDescriptorSize", "usize"),
            Struct::member("uniformBufferDescriptorSize", "usize"),
            Struct::member("robustUniformBufferDescriptorSize", "usize"),
            Struct::member("storageBufferDescriptorSize", "usize"),
            Struct::member("robustStorageBufferDescriptorSize", "usize"),
            Struct::member("inputAttachmentDescriptorSize", "usize"),
            Struct::member("accelerationStructureDescriptorSize", "usize"),
            Struct::member("maxSamplerDescriptorBufferRange", "VkDeviceSize"),
            Struct::member("maxResourceDescriptorBufferRange", "VkDeviceSize"),
            Struct::member("samplerDescriptorBufferAddressSpaceSize", "VkDeviceSize"),
            Struct::member("resourceDescriptorBufferAddressSpaceSize", "VkDeviceSize"),
            Struct::member("descriptorBufferAddressSpaceSize", "VkDeviceSize"),
        ],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Struct::typed(
        "PhysicalDeviceDescriptorBuferDensityMapProperties",
        "PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_DENSITY_MAP_PROPERTIES",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(1) as _,
        StructUsage::Sink,
        &[Struct::member("combinedImageSamplerDensityMapDescriptorSize", "usize")],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Struct::typed(
        "PhysicalDeviceDescriptorBufferFeatures",
        "PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_FEATURES",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(2) as _,
        StructUsage::Both,
        &[
            Struct::member("descriptorBuffer", "VkBool32"),
            Struct::member("descriptorBufferCaptureReplay", "VkBool32"),
            Struct::member("descriptorBufferImageLayoutIgnored", "VkBool32"),
            Struct::member("descriptorBufferPushDescriptors", "VkBool32"),
        ],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Struct::typed(
        "DescriptorAddressInfo",
        "DESCRIPTOR_ADDRESS_INFO",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(3) as _,
        StructUsage::Sink,
        &[
            Struct::member("address", "VkDeviceAddress"),
            Struct::member("range", "VkDeviceSize"),
            Struct::member("format", "VkFormat"),
        ],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Struct::typed(
        "DescriptorBufferBindingInfo",
        "DESCRIPTOR_BUFFER_BINDING_INFO",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(11) as _,
        StructUsage::Sink,
        &[
            Struct::member("address", "VkDeviceAddress"),
            Struct::member("usage", "VkBufferUsageFlags"),
        ],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Struct::typed(
        "DescriptorBufferBindingPushDescriptorBufferHandle",
        "DESCRIPTOR_BUFFER_BINDING_PUSH_DESCRIPTOR_BUFFER_HANDLE",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(12) as _,
        StructUsage::Sink,
        &[Struct::member("buffer", "VkBuffer")],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Element::Union(
        Union::new(
            "DescriptorData",
            &[
                Union::member("pSampler", "*const VkSampler"),
                Union::member("pCombinedImageSampler", "*const VkDescriptorImageInfo"),
                Union::member("pInputAttachmentImage", "*const VkDescriptorImageInfo"),
                Union::member("pSampledImage", "*const VkDescriptorImageInfo"),
                Union::member("pStorageImage", "*const VkDescriptorImageInfo"),
                Union::member("pUniformTexelBuffer", "*const VkDescriptorAddressInfoEXT"),
                Union::member("pStorageTexelBuffer", "*const VkDescriptorAddressInfoEXT"),
                Union::member("pUniformBuffer", "*const VkDescriptorAddressInfoEXT"),
                Union::member("pStorageBuffer", "*const VkDescriptorAddressInfoEXT"),
                Union::member("accelerationStructure", "VkDeviceAddress"),
            ],
        )
        .extension("EXT", "descriptor_buffer"),
    ),
    Struct::typed(
        "DescriptorGetInfo",
        "DESCRIPTOR_GET_INFO",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(4) as _,
        StructUsage::Source,
        &[
            Struct::member("r#type", "VkDescriptorType"),
            Struct::member("data", "VkDescriptorDataEXT"),
        ],
    )
    .non_debuggable()
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Struct::typed(
        "BufferCaptureDescriptorDataInfo",
        "BUFFER_CAPTURE_DESCRIPTOR_DATA_INFO",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(5) as _,
        StructUsage::Source,
        &[Struct::member("buffer", "VkBuffer")],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Struct::typed(
        "ImageCaptureDescriptorDataInfo",
        "IMAGE_CAPTURE_DESCRIPTOR_DATA_INFO",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(6) as _,
        StructUsage::Source,
        &[Struct::member("image", "VkImage")],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Struct::typed(
        "ImageViewCaptureDescriptorDataInfo",
        "IMAGE_VIEW_CAPTURE_DESCRIPTOR_DATA_INFO",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(7) as _,
        StructUsage::Source,
        &[Struct::member("imageView", "VkImageView")],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Struct::typed(
        "SamplerCaptureDescriptorDataInfo",
        "SAMPLER_CAPTURE_DESCRIPTOR_DATA_INFO",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(8) as _,
        StructUsage::Source,
        &[Struct::member("sampler", "VkSampler")],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Struct::typed(
        "OpaqueCaptureDescriptorDataCreateInfo",
        "OPAQUE_CAPTURE_DESCRIPTOR_DATA_CREATE_INFO",
        VK_EXT_DESCRIPTOR_BUFFER.ext_enum(10) as _,
        StructUsage::Source,
        &[Struct::member(
            "opaqueCaptureDescriptorData",
            "*const core::ffi::c_void",
        )],
    )
    .extensions(&[VK_EXT_DESCRIPTOR_BUFFER])
    .into_element(),
    Command::new(
        "GetDescriptorSetLayoutSize",
        &[
            ("device", "VkDevice"),
            ("layout", "VkDescriptorSetLayout"),
            ("pLayoutSizeInBytes", "*mut VkDeviceSize"),
        ],
    )
    .extension(VK_EXT_DESCRIPTOR_BUFFER)
    .into_element(),
    Command::new(
        "GetDescriptorSetLayoutBindingOffset",
        &[
            ("device", "VkDevice"),
            ("layout", "VkDescriptorSetLayout"),
            ("binding", "u32"),
            ("pOffset", "*mut VkDeviceSize"),
        ],
    )
    .extension(VK_EXT_DESCRIPTOR_BUFFER)
    .into_element(),
    Command::new(
        "GetDescriptor",
        &[
            ("device", "VkDevice"),
            ("pDescriptorInfo", "*const VkDescriptorGetInfoEXT"),
            ("dataSize", "usize"),
            ("pDescriptor", "*mut core::ffi::c_void"),
        ],
    )
    .extension(VK_EXT_DESCRIPTOR_BUFFER)
    .into_element(),
    Command::inst(
        "BindDescriptorBuffers",
        &[
            ("bufferCount", "u32"),
            ("pBindingInfos", "*const VkDescriptorBufferBindingInfoEXT"),
        ],
    )
    .extension(VK_EXT_DESCRIPTOR_BUFFER)
    .into_element(),
    Command::inst(
        "SetDescriptorBufferOffsets",
        &[
            ("pipelineBindPoint", "VkPipelineBindPoint"),
            ("layout", "VkPipelineLayout"),
            ("firstSet", "u32"),
            ("setCount", "u32"),
            ("pBufferIndices", "*const u32"),
            ("pOffsets", "*const VkDeviceSize"),
        ],
    )
    .extension(VK_EXT_DESCRIPTOR_BUFFER)
    .into_element(),
    Command::inst(
        "BindDescriptorBufferEmbeddedSamplers",
        &[
            ("pipelineBindPoint", "VkPipelineBindPoint"),
            ("layout", "VkPipelineLayout"),
            ("set", "u32"),
        ],
    )
    .extension(VK_EXT_DESCRIPTOR_BUFFER)
    .into_element(),
    Command::new(
        "GetBufferOpaqueCaptureDescriptorData",
        &[
            ("device", "VkDevice"),
            ("pInfo", "*const VkBufferCaptureDescriptorDataInfoEXT"),
            ("pData", "*mut core::ffi::c_void"),
        ],
    )
    .failable()
    .extension(VK_EXT_DESCRIPTOR_BUFFER)
    .into_element(),
    Command::new(
        "GetImageOpaqueCaptureDescriptorData",
        &[
            ("device", "VkDevice"),
            ("pInfo", "*const VkImageCaptureDescriptorDataInfoEXT"),
            ("pData", "*mut core::ffi::c_void"),
        ],
    )
    .failable()
    .extension(VK_EXT_DESCRIPTOR_BUFFER)
    .into_element(),
    Command::new(
        "GetImageViewOpaqueCaptureDescriptorData",
        &[
            ("device", "VkDevice"),
            ("pInfo", "*const VkImageViewCaptureDescriptorDataInfoEXT"),
            ("pData", "*mut core::ffi::c_void"),
        ],
    )
    .failable()
    .extension(VK_EXT_DESCRIPTOR_BUFFER)
    .into_element(),
    Command::new(
        "GetSamplerOpaqueCaptureDescriptorData",
        &[
            ("device", "VkDevice"),
            ("pInfo", "*const VkSamplerCaptureDescriptorDataInfoEXT"),
            ("pData", "*mut core::ffi::c_void"),
        ],
    )
    .failable()
    .extension(VK_EXT_DESCRIPTOR_BUFFER)
    .into_element(),
    // VK_EXT_external_memory_host
    VK_EXT_EXTERNAL_MEMORY_HOST.header_constants().into_element(),
    Bitmask::extending(
        "ExternalMemoryHandleTypeFlagBits",
        "EXTERNAL_MEMORY_HANDLE_TYPE",
        &[
            Bitmask::entry("HOST_ALLOCATION", 7).extension(VK_EXT_EXTERNAL_MEMORY_HOST),
            Bitmask::entry("HOST_MAPPED_FOREIGN_MEMORY", 8).extension(VK_EXT_EXTERNAL_MEMORY_HOST),
        ],
    )
    .extension(VK_KHR_EXTERNAL_MEMORY)
    .into_element(),
    Struct::typed(
        "ImportMemoryHostPointerInfo",
        "IMPORT_MEMORY_HOST_POINTER_INFO",
        VK_EXT_EXTERNAL_MEMORY_HOST.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("handleType", "VkExternalMemoryHandleTypeFlagsKHR"),
            Struct::member("pHostPointer", "*mut core::ffi::c_void"),
        ],
    )
    .extensions(&[VK_EXT_EXTERNAL_MEMORY_HOST])
    .into_element(),
    Struct::typed(
        "MemoryHostPointerProperties",
        "MEMORY_HOST_POINTER_PROPERTIES",
        VK_EXT_EXTERNAL_MEMORY_HOST.ext_enum(1) as _,
        StructUsage::Sink,
        &[Struct::member("memoryTypeBits", "u32")],
    )
    .extensions(&[VK_EXT_EXTERNAL_MEMORY_HOST])
    .into_element(),
    Struct::typed(
        "PhysicalDeviceExternalMemoryHostProperties",
        "PHYSICAL_DEVICE_EXTERNAL_MEMORY_HOST_PROPERTIES",
        VK_EXT_EXTERNAL_MEMORY_HOST.ext_enum(2) as _,
        StructUsage::Sink,
        &[Struct::member("minImportedHostPointerAlignment", "VkDeviceSize")],
    )
    .extensions(&[VK_EXT_EXTERNAL_MEMORY_HOST])
    .into_element(),
    Command::new(
        "GetMemoryHostPointerProperties",
        &[
            ("device", "VkDevice"),
            ("handleType", "VkExternalMemoryHandleTypeFlagsKHR"),
            ("pHostPointer", "*const core::ffi::c_void"),
            ("pMemoryHostPointerProperties", "*mut VkMemoryHostPointerPropertiesEXT"),
        ],
    )
    .failable()
    .extension(VK_EXT_EXTERNAL_MEMORY_HOST)
    .into_element(),
    // VK_EXT_vertex_attribute_divisor
    VK_EXT_VERTEX_ATTRIBUTE_DIVISOR.header_constants().into_element(),
    Struct::typed(
        "PhysicalDeviceVertexAttributeDivisorProperties",
        "PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_PROPERTIES",
        VK_EXT_VERTEX_ATTRIBUTE_DIVISOR.ext_enum(0) as _,
        StructUsage::Sink,
        &[Struct::member("maxVertexAttribDivisor", "u32")],
    )
    .extensions(&[VK_EXT_VERTEX_ATTRIBUTE_DIVISOR])
    .into_element(),
    Struct::new(
        "VertexInputBindingDivisorDescription",
        &[Struct::member("binding", "u32"), Struct::member("divisor", "u32")],
    )
    .extensions(&[VK_EXT_VERTEX_ATTRIBUTE_DIVISOR])
    .into_element(),
    Struct::typed(
        "PipelineVertexInputDivisorStateCreateInfo",
        "PIPELINE_VERTEX_INPUT_DIVISOR_STATE_CREATE_INFO",
        VK_EXT_VERTEX_ATTRIBUTE_DIVISOR.ext_enum(1) as _,
        StructUsage::Source,
        &[
            Struct::member("vertexBindingDivisorCount", "u32"),
            Struct::member(
                "pVertexBindingDivisors",
                "*const VkVertexInputBindingDivisorDescriptionEXT",
            ),
        ],
    )
    .extensions(&[VK_EXT_VERTEX_ATTRIBUTE_DIVISOR])
    .into_element(),
    // VK_EXT_sample_locations
    VK_EXT_SAMPLE_LOCATIONS.header_constants().into_element(),
    Bitmask::extending(
        "ImageCreateFlagBits",
        "IMAGE_CREATE",
        &[Bitmask::entry("SAMPLE_LOCATIONS_COMPATIBLE_DEPTH", 12).extension(VK_EXT_SAMPLE_LOCATIONS)],
    )
    .into_element(),
    Struct::new(
        "SampleLocation",
        &[
            Struct::member("x", "core::ffi::c_float"),
            Struct::member("y", "core::ffi::c_float"),
        ],
    )
    .extensions(&[VK_EXT_SAMPLE_LOCATIONS])
    .into_element(),
    Struct::typed(
        "SampleLocationsInfo",
        "SAMPLE_LOCATIONS_INFO",
        VK_EXT_SAMPLE_LOCATIONS.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("sampleLocationsPerPixel", "VkSampleCountFlags"),
            Struct::member("sampleLocationGridSize", "VkExtent2D"),
            Struct::member("sampleLocationsCount", "u32"),
            Struct::member("pSampleLocations", "*const VkSampleLocationEXT"),
        ],
    )
    .extensions(&[VK_EXT_SAMPLE_LOCATIONS])
    .into_element(),
    Struct::new(
        "AttachmentSampleLocations",
        &[
            Struct::member("attachmentIndex", "u32"),
            Struct::member("sampleLocationsInfo", "VkSampleLocationsInfoEXT"),
        ],
    )
    .extensions(&[VK_EXT_SAMPLE_LOCATIONS])
    .into_element(),
    Struct::new(
        "SubpassSampleLocations",
        &[
            Struct::member("subpassIndex", "u32"),
            Struct::member("sampleLocationsInfo", "VkSampleLocationsInfoEXT"),
        ],
    )
    .extensions(&[VK_EXT_SAMPLE_LOCATIONS])
    .into_element(),
    Struct::typed(
        "RenderPassSampleLocationsBeginInfo",
        "RENDER_PASS_SAMPLE_LOCATIONS_BEGIN_INFO",
        VK_EXT_SAMPLE_LOCATIONS.ext_enum(1) as _,
        StructUsage::Source,
        &[
            Struct::member("attachmentInitialSampleLocationsCount", "u32"),
            Struct::member(
                "pAttachmentInitialSampleLocations",
                "*const VkAttachmentSampleLocationsEXT",
            ),
            Struct::member("postSubpassSampleLocationsCount", "u32"),
            Struct::member("pPostSubpassSampleLocations", "*const VkSubpassSampleLocationsEXT"),
        ],
    )
    .extensions(&[VK_EXT_SAMPLE_LOCATIONS])
    .into_element(),
    Struct::typed(
        "PipelineSampleLocationsStateCreateInfo",
        "PIPELINE_SAMPLE_LOCATIONS_STATE_CREATE_INFO",
        VK_EXT_SAMPLE_LOCATIONS.ext_enum(2) as _,
        StructUsage::Source,
        &[
            Struct::member("sampleLocationsEnable", TY_VK_BOOL),
            Struct::member("sampleLocationsInfo", "VkSampleLocationsInfoEXT"),
        ],
    )
    .extensions(&[VK_EXT_SAMPLE_LOCATIONS])
    .into_element(),
    Struct::typed(
        "PhysicalDeviceSampleLocationsProperties",
        "PHYSICAL_DEVICE_SAMPLE_LOCATIONS_PROPERTIES",
        VK_EXT_SAMPLE_LOCATIONS.ext_enum(3) as _,
        StructUsage::Sink,
        &[
            Struct::member("sampleLocationSampleCounts", "VkSampleCountFlags"),
            Struct::member("maxSampleLocationGridSize", "VkExtent2D"),
            Struct::member("sampleLocationCoordinateRange", "[core::ffi::c_float; 2]"),
            Struct::member("sampleLocationSubpixelBits", "u32"),
            Struct::member("variableSampleLocations", TY_VK_BOOL),
        ],
    )
    .extensions(&[VK_EXT_SAMPLE_LOCATIONS])
    .into_element(),
    Struct::typed(
        "MultisampleProperties",
        "MULTISAMPLE_PROPERTIES",
        VK_EXT_SAMPLE_LOCATIONS.ext_enum(4) as _,
        StructUsage::Sink,
        &[Struct::member("maxSampleLocationGridSize", "VkExtent2D")],
    )
    .extensions(&[VK_EXT_SAMPLE_LOCATIONS])
    .into_element(),
    Command::inst(
        "SetSampleLocations",
        &[("pSampleLocationsInfo", "*const VkSampleLocationsInfoEXT")],
    )
    .extension(VK_EXT_SAMPLE_LOCATIONS)
    .into_element(),
    Command::new(
        "GetPhysicalDeviceMultisampleProperties",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("samples", "VkSampleCountFlags"),
            ("pMultisampleProperties", "*mut VkMultisamplePropertiesEXT"),
        ],
    )
    .extension(VK_EXT_SAMPLE_LOCATIONS)
    .into_element(),
    // VK_NV_fragment_coverage_to_color
    VK_NV_FRAGMENT_COVERAGE_TO_COLOR.header_constants().into_element(),
    Bitmask::new(
        "PipelineCoverageToColorStateCreateFlags",
        "PipelineCoverageToColorStateCreateFlagBits",
        "PIPELINE_COVERAGE_TO_COLOR_STATE_CREATE",
        &[],
    )
    .extension(VK_NV_FRAGMENT_COVERAGE_TO_COLOR)
    .into_element(),
    Struct::typed(
        "PipelineCoverageToColorStateCreateInfo",
        "PIPELINE_COVERAGE_TO_COLOR_STATE_CREATE_INFO",
        VK_NV_FRAGMENT_COVERAGE_TO_COLOR.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("flags", "VkPipelineCoverageToColorStateCreateFlagsNV"),
            Struct::member("coverageToColorEnable", TY_VK_BOOL),
            Struct::member("coverageToColorLocation", "u32"),
        ],
    )
    .extensions(&[VK_NV_FRAGMENT_COVERAGE_TO_COLOR])
    .into_element(),
    // VK_NV_framebuffer_mixed_samples
    VK_NV_FRAMEBUFFER_MIXED_SAMPLES.header_constants().into_element(),
    Enum::new(
        "CoverageModulationMode",
        "COVERAGE_MODULATION_MODE",
        &[
            Enum::member("NONE", 0),
            Enum::member("RGB", 1),
            Enum::member("ALPHA", 2),
            Enum::member("RGBA", 3),
        ],
    )
    .extension(VK_NV_FRAMEBUFFER_MIXED_SAMPLES)
    .into_element(),
    Bitmask::new(
        "PipelineCoverageModulationStateCreateFlags",
        "PipelineCoverageModulationStateCreateFlagBits",
        "PIPELINE_COVERAGE_MODULATION_STATE_CREATE",
        &[],
    )
    .extension(VK_NV_FRAMEBUFFER_MIXED_SAMPLES)
    .into_element(),
    Struct::typed(
        "PipelineCoverageModulationStateCreateInfo",
        "PIPELINE_COVERAGE_MODULATION_STATE_CREATE_INFO",
        VK_NV_FRAMEBUFFER_MIXED_SAMPLES.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("flags", "VkPipelineCoverageModulationStateCreateFlagsNV"),
            Struct::member("coverageModulationMode", "VkCoverageModulationModeNV"),
            Struct::member("coverageModulationTableEnable", TY_VK_BOOL),
            Struct::member("coverageModulationTableCount", "u32"),
            Struct::member("pCoverageModulationTable", "*const core::ffi::c_float"),
        ],
    )
    .extensions(&[VK_NV_FRAMEBUFFER_MIXED_SAMPLES])
    .into_element(),
    // VK_EXT_global_priority
    VK_EXT_GLOBAL_PRIORITY.header_constants().into_element(),
    Enum::new(
        "QueueGlobalPriority",
        "QUEUE_GLOBAL_PRIORITY",
        &[
            Enum::member("LOW", 128),
            Enum::member("MEDIUM", 256),
            Enum::member("HIGH", 512),
            Enum::member("REALTIME", 1024),
        ],
    )
    .extension(VK_EXT_GLOBAL_PRIORITY)
    .into_element(),
    Struct::typed(
        "DeviceQueueGlobalPriorityCreateInfo",
        "DEVICE_QUEUE_GLOBAL_PRIORITY_CREATE_INFO",
        VK_EXT_GLOBAL_PRIORITY.ext_enum(0) as _,
        StructUsage::Source,
        &[Struct::member("globalPriority", "VkQueueGlobalPriorityEXT")],
    )
    .extensions(&[VK_EXT_GLOBAL_PRIORITY])
    .into_element(),
    // VK_NV_viewport_swizzle
    VK_NV_VIEWPORT_SWIZZLE.header_constants().into_element(),
    Enum::new(
        "ViewportCoordinateSwizzle",
        "VIEWPORT_COORDINATE_SWIZZLE",
        &[
            Enum::member("POSITIVE_X", 0),
            Enum::member("NEGATIVE_X", 1),
            Enum::member("POSITIVE_Y", 2),
            Enum::member("NEGATIVE_Y", 3),
            Enum::member("POSITIVE_Z", 4),
            Enum::member("NEGATIVE_Z", 5),
            Enum::member("POSITIVE_W", 6),
            Enum::member("NEGATIVE_W", 7),
        ],
    )
    .extension(VK_NV_VIEWPORT_SWIZZLE)
    .into_element(),
    Bitmask::new(
        "PipelineViewportSwizzleStateCreateFlags",
        "PipelineViewportSwizzleStateCreateFlagBits",
        "PIPELINE_VIEWPORT_SWIZZLE_STATE_CREATE",
        &[],
    )
    .extension(VK_NV_VIEWPORT_SWIZZLE)
    .into_element(),
    Struct::new(
        "ViewportSwizzle",
        &[
            Struct::member("x", "VkViewportCoordinateSwizzleNV"),
            Struct::member("y", "VkViewportCoordinateSwizzleNV"),
            Struct::member("z", "VkViewportCoordinateSwizzleNV"),
            Struct::member("w", "VkViewportCoordinateSwizzleNV"),
        ],
    )
    .extensions(&[VK_NV_VIEWPORT_SWIZZLE])
    .into_element(),
    Struct::typed(
        "PipelineViewportSwizzleStateCreateInfo",
        "PIPELINE_VIEWPORT_SWIZZLE_STATE_CREATE_INFO",
        VK_NV_VIEWPORT_SWIZZLE.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("viewportCount", "u32"),
            Struct::member("pViewportSwizzles", "*const VkViewportSwizzleNV"),
        ],
    )
    .extensions(&[VK_NV_VIEWPORT_SWIZZLE])
    .into_element(),
    // VK_EXT_hdr_metadata
    VK_EXT_HDR_METADATA.header_constants().into_element(),
    Struct::new(
        "XYColor",
        &[
            Struct::member("x", "core::ffi::c_float"),
            Struct::member("y", "core::ffi::c_float"),
        ],
    )
    .extensions(&[VK_EXT_HDR_METADATA])
    .into_element(),
    Struct::typed(
        "HdrMetadata",
        "HDR_METADATA",
        VK_EXT_HDR_METADATA.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("displayPrimaryRed", "VkXYColorEXT"),
            Struct::member("displayPrimaryGreen", "VkXYColorEXT"),
            Struct::member("displayPrimaryBlue", "VkXYColorEXT"),
            Struct::member("whitePoint", "VkXYColorEXT"),
            Struct::member("maxLuminance", "core::ffi::c_float"),
            Struct::member("minLuminance", "core::ffi::c_float"),
            Struct::member("maxContentLightLevel", "core::ffi::c_float"),
            Struct::member("maxFrameAverageLightLevel", "core::ffi::c_float"),
        ],
    )
    .extensions(&[VK_EXT_HDR_METADATA])
    .into_element(),
    // VK_EXT_display_control
    VK_EXT_DISPLAY_CONTROL.header_constants().into_element(),
    Enum::new(
        "DisplayPowerState",
        "DISPLAY_POWER_STATE",
        &[
            Enum::member("OFF", 0),
            Enum::member("SUSPEND", 1),
            Enum::member("ON", 2),
        ],
    )
    .extension(VK_EXT_DISPLAY_CONTROL)
    .into_element(),
    Enum::new(
        "DeviceEventType",
        "DEVICE_EVENT_TYPE",
        &[Enum::member("DISPLAY_HOTPLUG", 0)],
    )
    .extension(VK_EXT_DISPLAY_CONTROL)
    .into_element(),
    Enum::new(
        "DisplayEventType",
        "DISPLAY_EVENT_TYPE",
        &[Enum::member("FIRST_PIXEL_OUT", 0)],
    )
    .extension(VK_EXT_DISPLAY_CONTROL)
    .into_element(),
    Struct::typed(
        "DisplayPowerInfo",
        "DISPLAY_POWER_INFO",
        VK_EXT_DISPLAY_CONTROL.ext_enum(0) as _,
        StructUsage::Source,
        &[Struct::member("powerState", "VkDisplayPowerStateEXT")],
    )
    .extensions(&[VK_EXT_DISPLAY_CONTROL])
    .into_element(),
    Struct::typed(
        "DeviceEventInfo",
        "DEVICE_EVENT_INFO",
        VK_EXT_DISPLAY_CONTROL.ext_enum(1) as _,
        StructUsage::Source,
        &[Struct::member("deviceEvent", "VkDeviceEventTypeEXT")],
    )
    .extensions(&[VK_EXT_DISPLAY_CONTROL])
    .into_element(),
    Struct::typed(
        "DisplayEventInfo",
        "DISPLAY_EVENT_INFO",
        VK_EXT_DISPLAY_CONTROL.ext_enum(2) as _,
        StructUsage::Source,
        &[Struct::member("displayEVent", "VkDisplayEventTypeEXT")],
    )
    .extensions(&[VK_EXT_DISPLAY_CONTROL])
    .into_element(),
    Struct::typed(
        "SwapchainCounterCreateInfo",
        "SWAPCHAIN_COUNTER_CREATE_INFO",
        VK_EXT_DISPLAY_CONTROL.ext_enum(3) as _,
        StructUsage::Source,
        &[Struct::member("surfaceCounters", "VkSurfaceCounterFlagsEXT")],
    )
    .extensions(&[VK_EXT_DISPLAY_CONTROL])
    .into_element(),
    Command::new(
        "DisplayPowerControl",
        &[
            ("device", "VkDevice"),
            ("display", "VkDisplayKHR"),
            ("pDisplayPowerInfo", "*const VkDisplayPowerInfoEXT"),
        ],
    )
    .failable()
    .extension(VK_EXT_DISPLAY_CONTROL)
    .into_element(),
    Command::new(
        "RegisterDeviceEvent",
        &[
            ("device", "VkDevice"),
            ("pDeviceEventInfo", "*const VkDeviceEventInfoEXT"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pFence", "*mut VkFence"),
        ],
    )
    .failable()
    .extension(VK_EXT_DISPLAY_CONTROL)
    .into_element(),
    Command::new(
        "RegisterDisplayEvent",
        &[
            ("device", "VkDevice"),
            ("pDisplayEventInfo", "*const VkDisplayEventInfoEXT"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pFence", "*mut VkFence"),
        ],
    )
    .failable()
    .extension(VK_EXT_DISPLAY_CONTROL)
    .into_element(),
    Command::new(
        "GetSwapchainCounter",
        &[
            ("device", "VkDevice"),
            ("swapchain", "VkSwapchainKHR"),
            ("counter", "VkSurfaceCounterFlagsEXT"),
            ("pCounterValue", "*mut u64"),
        ],
    )
    .failable()
    .extension(VK_EXT_DISPLAY_CONTROL)
    .into_element(),
    // VK_GOOGLE_display_timing
    VK_GOOGLE_DISPLAY_TIMING.header_constants().into_element(),
    Struct::new("RefreshCycleDuration", &[Struct::member("refreshDuration", "u64")])
        .extensions(&[VK_GOOGLE_DISPLAY_TIMING])
        .into_element(),
    Struct::new(
        "PastPresentationTiming",
        &[
            Struct::member("presentID", "u32"),
            Struct::member("desiredPresentTime", "u64"),
            Struct::member("actualPresentTime", "u64"),
            Struct::member("earliestPresentTime", "u64"),
            Struct::member("presentMargin", "u64"),
        ],
    )
    .extensions(&[VK_GOOGLE_DISPLAY_TIMING])
    .into_element(),
    Struct::new(
        "PresentTime",
        &[
            Struct::member("presentID", "u32"),
            Struct::member("desiredPresentTime", "u64"),
        ],
    )
    .extensions(&[VK_GOOGLE_DISPLAY_TIMING])
    .into_element(),
    Struct::typed(
        "PresentTimesInfo",
        "PRESENT_TIMES_INFO",
        VK_GOOGLE_DISPLAY_TIMING.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("swapchainCount", "u32"),
            Struct::member("pTimes", "*const VkPresentTimeGOOGLE"),
        ],
    )
    .extensions(&[VK_GOOGLE_DISPLAY_TIMING])
    .into_element(),
    Command::new(
        "GetRefreshCycleDuration",
        &[
            ("device", "VkDevice"),
            ("swapchain", "VkSwapchainKHR"),
            ("pDisplayTimingProperties", "*mut VkRefreshCycleDurationGOOGLE"),
        ],
    )
    .failable()
    .extension(VK_GOOGLE_DISPLAY_TIMING)
    .into_element(),
    Command::new(
        "GetPastPresentationTiming",
        &[
            ("device", "VkDevice"),
            ("swapchain", "VkSwapchainKHR"),
            ("pPresentationTimingCount", "*mut u32"),
            ("pPresentationTimings", "*mut VkPastPresentationTimingGOOGLE"),
        ],
    )
    .failable()
    .extension(VK_GOOGLE_DISPLAY_TIMING)
    .into_element(),
    // VK_KHR_shared_presentable_image
    VK_KHR_SHARED_PRESENTABLE_IMAGE.header_constants().into_element(),
    Enum::extending(
        "ImageLayout",
        "IMAGE_LAYOUT",
        &[
            Enum::member("SHARED_PRESENT", VK_KHR_SHARED_PRESENTABLE_IMAGE.ext_enum(0) as _)
                .extension(VK_KHR_SHARED_PRESENTABLE_IMAGE),
        ],
    )
    .into_element(),
    Struct::typed(
        "SharedPresentSurfaceCapabilities",
        "SHARED_PRESENT_SURFACE_CAPABILITIES",
        VK_KHR_SHARED_PRESENTABLE_IMAGE.ext_enum(0) as _,
        StructUsage::Sink,
        &[Struct::member("sharedPresentSupportedUsageFlags", "VkImageUsageFlags")],
    )
    .extensions(&[VK_KHR_SHARED_PRESENTABLE_IMAGE])
    .into_element(),
    Command::new(
        "GetSwapchainStatus",
        &[("device", "VkDevice"), ("swapchain", "VkSwapchainKHR")],
    )
    .failable()
    .extension(VK_KHR_SHARED_PRESENTABLE_IMAGE)
    .into_element(),
    // VK_AMD_rasterization_order
    VK_AMD_RASTERIZATION_ORDER.header_constants().into_element(),
    Enum::new(
        "RasterizationOrder",
        "RASTERIZATION_ORDER",
        &[Enum::member("STRICT", 0), Enum::member("RELAXED", 1)],
    )
    .extension(VK_AMD_RASTERIZATION_ORDER)
    .into_element(),
    Struct::typed(
        "PipelineRasterizationStateRasterizationOrder",
        "PIPELINE_RASTERIZATION_STATE_RASTERIZATION_ORDER",
        VK_AMD_RASTERIZATION_ORDER.ext_enum(0) as _,
        StructUsage::Source,
        &[Struct::member("rasterizationOrder", "VkRasterizationOrderAMD")],
    )
    .extensions(&[VK_AMD_RASTERIZATION_ORDER])
    .into_element(),
    // VK_AMD_texture_gather_bias_lod
    VK_AMD_TEXTURE_GATHER_BIAS_LOD.header_constants().into_element(),
    Struct::typed(
        "TextureLODGatherFormatProperties",
        "TEXTURE_LOD_GATHER_FORMAT_PROPERTIES",
        VK_AMD_TEXTURE_GATHER_BIAS_LOD.ext_enum(0) as _,
        StructUsage::Sink,
        &[Struct::member("supportsTextureGatherLODBiasAMD", TY_VK_BOOL)],
    )
    .extensions(&[VK_AMD_TEXTURE_GATHER_BIAS_LOD])
    .into_element(),
    // VK_NN_vi_surface
    VK_NN_VI_SURFACE.header_constants().into_element(),
    Bitmask::new(
        "ViSurfaceCreateFlags",
        "ViSurfaceCreateFlagBits",
        "VI_SURFACE_CREATE",
        &[],
    )
    .extension(VK_NN_VI_SURFACE)
    .into_element(),
    Struct::typed(
        "ViSurfaceCreateInfo",
        "VI_SURFACE_CREATE_INFO",
        VK_NN_VI_SURFACE.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("flags", "VkViSurfaceCreateFlagsNN"),
            Struct::member("window", "*mut core::ffi::c_void"),
        ],
    )
    .extensions(&[VK_NN_VI_SURFACE])
    .into_element(),
    Command::new(
        "CreateViSurface",
        &[
            ("instance", "VkInstance"),
            ("pCreateInfo", "*const VkViSurfaceCreateInfoNN"),
            ("pAllocator", "*const VkAllocationCallbacks"),
            ("pSurface", "*mut VkSurfaceKHR"),
        ],
    )
    .failable()
    .static_callable()
    .extension(VK_NN_VI_SURFACE)
    .into_element(),
    // VK_EXT_display_surface_counter
    VK_EXT_DISPLAY_SURFACE_COUNTER.header_constants().into_element(),
    Bitmask::new(
        "SurfaceCounterFlags",
        "SurfaceCounterFlagBits",
        "SURFACE_COUNTER",
        &[Bitmask::entry("VBLANK", 0)],
    )
    .extension(VK_EXT_DISPLAY_SURFACE_COUNTER)
    .into_element(),
    Struct::typed(
        "SurfaceCapabilities2",
        "SURFACE_CAPABILITIES2",
        VK_EXT_DISPLAY_SURFACE_COUNTER.ext_enum(0) as _,
        StructUsage::Sink,
        &[
            Struct::member("minImageCount", "u32"),
            Struct::member("maxImageCount", "u32"),
            Struct::member("currentExtent", "VkExtent2D"),
            Struct::member("minImageExtent", "VkExtent2D"),
            Struct::member("maxImageExtent", "VkExtent2D"),
            Struct::member("maxImageArrayLayers", "u32"),
            Struct::member("supportedTransforms", "VkSurfaceTransformFlagsKHR"),
            Struct::member("currentTransform", "VkSurfaceTransformFlagsKHR"),
            Struct::member("supportedCompositeAlpha", "VkCompositeAlphaFlagsKHR"),
            Struct::member("supportedUsageFlags", "VkImageUsageFlags"),
            Struct::member("supportedSurfaceCounters", "VkSurfaceCounterFlagsEXT"),
        ],
    )
    .extensions(&[VK_EXT_DISPLAY_SURFACE_COUNTER])
    .into_element(),
    Command::new(
        "GetPhysicalDeviceSurfaceCapabilities2",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("surface", "VkSurfaceKHR"),
            ("pSurfaceCapabilities", "*mut VkSurfaceCapabilities2EXT"),
        ],
    )
    .failable()
    .extension(VK_EXT_DISPLAY_SURFACE_COUNTER)
    .into_element(),
    // VK_EXT_debug_marker
    VK_EXT_DEBUG_MARKER.header_constants().into_element(),
    Struct::typed(
        "DebugMarkerObjectNameInfo",
        "DEBUG_MARKER_OBJECT_NAME_INFO",
        VK_EXT_DEBUG_MARKER.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("objectType", "VkDebugReportObjectTypeEXT"),
            Struct::member("object", "u64"),
            Struct::member("pObjectName", "*const core::ffi::c_char"),
        ],
    )
    .extensions(&[VK_EXT_DEBUG_MARKER])
    .into_element(),
    Struct::typed(
        "DebugMarkerObjectTagInfo",
        "DEBUG_MARKER_OBJECT_TAG_INFO",
        VK_EXT_DEBUG_MARKER.ext_enum(1) as _,
        StructUsage::Source,
        &[
            Struct::member("objectType", "VkDebugReportObjectTypeEXT"),
            Struct::member("object", "u64"),
            Struct::member("tagName", "u64"),
            Struct::member("tagSize", "usize"),
            Struct::member("pTag", "*const core::ffi::c_void"),
        ],
    )
    .extensions(&[VK_EXT_DEBUG_MARKER])
    .into_element(),
    Struct::typed(
        "DebugMarkerMarkerInfo",
        "DEBUG_MARKER_MARKER_INFO",
        VK_EXT_DEBUG_MARKER.ext_enum(2) as _,
        StructUsage::Source,
        &[
            Struct::member("pMarkerName", "*const core::ffi::c_char"),
            Struct::member("color", "[core::ffi::c_float; 4]"),
        ],
    )
    .extensions(&[VK_EXT_DEBUG_MARKER])
    .into_element(),
    Command::new(
        "DebugMarkerSetObjectTag",
        &[
            ("device", "VkDevice"),
            ("pTagInfo", "*const VkDebugMarkerObjectTagInfoEXT"),
        ],
    )
    .failable()
    .extension(VK_EXT_DEBUG_MARKER)
    .into_element(),
    Command::new(
        "DebugMarkerSetObjectName",
        &[
            ("device", "VkDevice"),
            ("pNameInfo", "*const VkDebugMarkerObjectNameInfoEXT"),
        ],
    )
    .failable()
    .extension(VK_EXT_DEBUG_MARKER)
    .into_element(),
    Command::inst(
        "DebugMarkerBegin",
        &[("pMarkerInfo", "*const VkDebugMarkerMarkerInfoEXT")],
    )
    .extension(VK_EXT_DEBUG_MARKER)
    .into_element(),
    Command::inst("DebugMarkerEnd", &[])
        .extension(VK_EXT_DEBUG_MARKER)
        .into_element(),
    Command::inst(
        "DebugMarkerInsert",
        &[("pMarkerInfo", "*const VkDebugMarkerMarkerInfoEXT")],
    )
    .extension(VK_EXT_DEBUG_MARKER)
    .into_element(),
    // VK_KHR_incremental_present
    VK_KHR_INCREMENTAL_PRESENT.header_constants().into_element(),
    Struct::new(
        "RectLayer",
        &[
            Struct::member("offset", "VkOffset2D"),
            Struct::member("extent", "VkExtent2D"),
            Struct::member("layer", "u32"),
        ],
    )
    .extensions(&[VK_KHR_INCREMENTAL_PRESENT])
    .into_element(),
    Struct::new(
        "PresentRegion",
        &[
            Struct::member("rectangleCount", "u32"),
            Struct::member("pRectangles", "*const VkRectLayerKHR"),
        ],
    )
    .extensions(&[VK_KHR_INCREMENTAL_PRESENT])
    .into_element(),
    Struct::typed(
        "PresentRegions",
        "PRESENT_REGIONS",
        VK_KHR_INCREMENTAL_PRESENT.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("swapchainCount", "u32"),
            Struct::member("pRegions", "*const VkPresentRegionKHR"),
        ],
    )
    .extensions(&[VK_KHR_INCREMENTAL_PRESENT])
    .into_element(),
    // VK_NV_clip_space_w_scaling
    VK_NV_CLIP_SPACE_W_SCALING.header_constants().into_element(),
    Enum::extending(
        "DynamicState",
        "DYNAMIC_STATE",
        &[
            Enum::member("VIEWPORT_W_SCALING", VK_NV_CLIP_SPACE_W_SCALING.ext_enum(0) as _)
                .extension(VK_NV_CLIP_SPACE_W_SCALING),
        ],
    )
    .into_element(),
    Struct::new(
        "ViewportWScaling",
        &[
            Struct::member("xcoeff", "core::ffi::c_float"),
            Struct::member("ycoeff", "core::ffi::c_float"),
        ],
    )
    .extensions(&[VK_NV_CLIP_SPACE_W_SCALING])
    .into_element(),
    Struct::typed(
        "PipelineViewportWScalingStateCreateInfo",
        "PIPELINE_VIEWPORT_W_SCALING_STATE_CREATE_INFO",
        VK_NV_CLIP_SPACE_W_SCALING.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("viewportWScalingEnable", TY_VK_BOOL),
            Struct::member("viewportCount", "u32"),
            Struct::member("pViewportWScalings", "*const VkViewportWScalingNV"),
        ],
    )
    .extensions(&[VK_NV_CLIP_SPACE_W_SCALING])
    .into_element(),
    Command::inst(
        "SetViewportWScaling",
        &[
            ("firstViewport", "u32"),
            ("viewportCount", "u32"),
            ("pViewportWScalings", "*const VkViewportWScalingNV"),
        ],
    )
    .extension(VK_NV_CLIP_SPACE_W_SCALING)
    .into_element(),
    // VK_NV_fill_rectangle
    VK_NV_FILL_RECTANGLE.header_constants().into_element(),
    Enum::extending(
        "PolygonMode",
        "POLYGON_MODE",
        &[Enum::member("FILL_RECTANGLE", VK_NV_FILL_RECTANGLE.ext_enum(0) as _).extension(VK_NV_FILL_RECTANGLE)],
    )
    .into_element(),
    // VK_EXT_conservative_rasterization
    VK_EXT_CONSERVATIVE_RASTERIZATION.header_constants().into_element(),
    Enum::new(
        "ConservativeRasterizationMode",
        "CONSERVATIVE_RASTERIZATION_MODE",
        &[
            Enum::member("DISABLED", 0),
            Enum::member("OVERESTIMATE", 1),
            Enum::member("UNDERESTIMATE", 2),
        ],
    )
    .extension(VK_EXT_CONSERVATIVE_RASTERIZATION)
    .into_element(),
    Bitmask::new(
        "PipelineRasterizationConservativeStateCreateFlags",
        "PipelineRasterizationConservativeStateCreateFlagBits",
        "PIPELINE_RASTERIZATION_CONSERVATIVE_STATE",
        &[],
    )
    .extension(VK_EXT_CONSERVATIVE_RASTERIZATION)
    .into_element(),
    Struct::typed(
        "PhysicalDeviceConservativeRasterizationProperties",
        "PHYSICAL_DEVICE_CONSERVATIVE_RASTERIZATION_PROPERTIES",
        VK_EXT_CONSERVATIVE_RASTERIZATION.ext_enum(0) as _,
        StructUsage::Sink,
        &[
            Struct::member("primitiveOverestimationSize", "core::ffi::c_float"),
            Struct::member("maxExtraPrimitiveOverestimationSize", "core::ffi::c_float"),
            Struct::member("extraPrimitiveOverestimationSizeGranularity", "core::ffi::c_float"),
            Struct::member("primitiveUnderestimation", TY_VK_BOOL),
            Struct::member("conservativePointAndLineRasterization", TY_VK_BOOL),
            Struct::member("degenerateTrianglesRasterized", TY_VK_BOOL),
            Struct::member("degenerateLinesRasterized", TY_VK_BOOL),
            Struct::member("fullyCoveredFragmentShaderInputVariable", TY_VK_BOOL),
            Struct::member("conservativeRasterizationPostDepthCoverage", TY_VK_BOOL),
        ],
    )
    .extensions(&[VK_EXT_CONSERVATIVE_RASTERIZATION])
    .into_element(),
    Struct::typed(
        "PipelineRasterizationConservativeStateCreateInfo",
        "PIPELINE_RASTERIZATION_CONSERVATIVE_STATE_CREATE_INFO",
        VK_EXT_CONSERVATIVE_RASTERIZATION.ext_enum(1) as _,
        StructUsage::Source,
        &[
            Struct::member("flags", "VkPipelineRasterizationConservativeStateCreateFlagsEXT"),
            Struct::member("conservativeRasterizationMode", "VkConservativeRasterizationModeEXT"),
            Struct::member("extraPrimitiveOverestimationSize", "core::ffi::c_float"),
        ],
    )
    .extensions(&[VK_EXT_CONSERVATIVE_RASTERIZATION])
    .into_element(),
    // VK_EXT_discard_rectangles
    VK_EXT_DISCARD_RECTANGLES.header_constants().into_element(),
    Enum::extending(
        "DynamicState",
        "DYNAMIC_STATE",
        &[
            Enum::member("DISCARD_RECTANGLE", VK_EXT_DISCARD_RECTANGLES.ext_enum(0) as _)
                .extension(VK_EXT_DISCARD_RECTANGLES),
        ],
    )
    .into_element(),
    Enum::new(
        "DiscardRectangleMode",
        "DISCARD_RECTANGLE_MODE",
        &[Enum::member("INCLUSIVE", 0), Enum::member("EXCLUSIVE", 1)],
    )
    .extension(VK_EXT_DISCARD_RECTANGLES)
    .into_element(),
    Bitmask::new(
        "PipelineDiscardRectangleStateCreateFlags",
        "PipelineDiscardRectangleStateCreateFlagBits",
        "PIPELINE_DISCARD_RECTANGLE_STATE",
        &[],
    )
    .extension(VK_EXT_DISCARD_RECTANGLES)
    .into_element(),
    Struct::typed(
        "PhysicalDeviceDiscardRectangleProperties",
        "PHYSICAL_DEVICE_DISCARD_RECTANGLE_PROPERTIES",
        VK_EXT_DISCARD_RECTANGLES.ext_enum(0) as _,
        StructUsage::Sink,
        &[Struct::member("maxDiscardRectangles", "u32")],
    )
    .extensions(&[VK_EXT_DISCARD_RECTANGLES])
    .into_element(),
    Struct::typed(
        "PipelineDiscardRectangleStateCreateInfo",
        "PIPELINE_DISCARD_RECTANGLE_STATE_CREATE_INFO",
        VK_EXT_DISCARD_RECTANGLES.ext_enum(1) as _,
        StructUsage::Source,
        &[
            Struct::member("flags", "VkPipelineDiscardRectangleStateCreateFlagsEXT"),
            Struct::member("discardRectangleMode", "VkDiscardRectangleModeEXT"),
            Struct::member("discardRectangleCount", "u32"),
            Struct::member("pDiscardRectangles", "*const VkRect2D"),
        ],
    )
    .extensions(&[VK_EXT_DISCARD_RECTANGLES])
    .into_element(),
    Command::inst(
        "SetDiscardRectangle",
        &[
            ("firstDiscardRectangle", "u32"),
            ("discardRectangleCount", "u32"),
            ("pDiscardRectangles", "*const VkRect2D"),
        ],
    )
    .extension(VK_EXT_DISCARD_RECTANGLES)
    .into_element(),
    // VK_EXT_image_drm_format_modifier
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_EXT_IMAGE_DRM_FORMAT_MODIFIER)),
    Element::Enum(Enum::extending(
        "ImageTiling",
        "IMAGE_TILING",
        &[
            Enum::member("DRM_FORMAT_MODIFIER", VK_EXT_IMAGE_DRM_FORMAT_MODIFIER.ext_enum(0) as _)
                .extension(VK_EXT_IMAGE_DRM_FORMAT_MODIFIER),
        ],
    )),
    Element::Bitmask(Bitmask::extending(
        "ImageAspectFlagBits",
        "IMAGE_ASPECT",
        &[
            Bitmask::entry("MEMORY_PLANE_0", 7).extension(VK_EXT_IMAGE_DRM_FORMAT_MODIFIER),
            Bitmask::entry("MEMORY_PLANE_1", 8).extension(VK_EXT_IMAGE_DRM_FORMAT_MODIFIER),
            Bitmask::entry("MEMORY_PLANE_2", 9).extension(VK_EXT_IMAGE_DRM_FORMAT_MODIFIER),
            Bitmask::entry("MEMORY_PLANE_3", 10).extension(VK_EXT_IMAGE_DRM_FORMAT_MODIFIER),
        ],
    )),
    Element::Struct(
        Struct::new(
            "DrmFormatModifierProperties",
            &[
                Struct::member("drmFormatModifier", "u64"),
                Struct::member("drmFormatModifierPlaneCount", "u32"),
                Struct::member("drmFormatModifierTilingFeatures", "VkFormatFeatureFlags"),
            ],
        )
        .extensions(&[VK_EXT_IMAGE_DRM_FORMAT_MODIFIER]),
    ),
    Element::Struct(
        Struct::typed(
            "DrmFormatModifierPropertiesList",
            "DRM_FORMAT_MODIFIER_PROPERTIES_LIST",
            VK_EXT_IMAGE_DRM_FORMAT_MODIFIER.ext_enum(0) as _,
            StructUsage::Sink,
            &[
                Struct::member("drmFormatModifierCount", "u32"),
                Struct::member("pDrmFormatModifierProperties", "*mut VkDrmFormatModifierPropertiesEXT"),
            ],
        )
        .extensions(&[VK_EXT_IMAGE_DRM_FORMAT_MODIFIER]),
    ),
    Element::Struct(
        Struct::typed(
            "PhysicalDeviceImageDrmFormatModifierInfo",
            "PHYSICAL_DEVICE_IMAGE_DRM_FORMAT_MODIFIER_INFO",
            VK_EXT_IMAGE_DRM_FORMAT_MODIFIER.ext_enum(2) as _,
            StructUsage::Source,
            &[
                Struct::member("drmFormatModifer", "u64"),
                Struct::member("sharingMode", "VkSharingMode"),
                Struct::member("queueFamilyIndexCount", "u32"),
                Struct::member("pQueueFamilyIndices", "*const u32"),
            ],
        )
        .extensions(&[VK_EXT_IMAGE_DRM_FORMAT_MODIFIER]),
    ),
    Element::Struct(
        Struct::typed(
            "ImageDrmFormatModifierListCreateInfo",
            "IMAGE_DRM_FORMAT_MODIFIER_LIST_CREATE_INFO",
            VK_EXT_IMAGE_DRM_FORMAT_MODIFIER.ext_enum(3) as _,
            StructUsage::Source,
            &[
                Struct::member("drmFormatModifierCount", "u32"),
                Struct::member("pDrmFormatModifiers", "*const u64"),
            ],
        )
        .extensions(&[VK_EXT_IMAGE_DRM_FORMAT_MODIFIER]),
    ),
    Element::Struct(
        Struct::typed(
            "ImageDrmFormatModifierExplicitCreateInfo",
            "IMAGE_DRM_FORMAT_MODIFIER_EXPLICIT_CREATE_INFO",
            VK_EXT_IMAGE_DRM_FORMAT_MODIFIER.ext_enum(4) as _,
            StructUsage::Source,
            &[
                Struct::member("drmFormatModifier", "u64"),
                Struct::member("drmFormatModifierPlaneCount", "u32"),
                Struct::member("pPlaneLayouts", "*const VkSubresourceLayout"),
            ],
        )
        .extensions(&[VK_EXT_IMAGE_DRM_FORMAT_MODIFIER]),
    ),
    Element::Struct(
        Struct::typed(
            "ImageDrmFormatModifierProperties",
            "IMAGE_DRM_FORMAT_MODIFIER_PROPERTIES",
            VK_EXT_IMAGE_DRM_FORMAT_MODIFIER.ext_enum(5) as _,
            StructUsage::Sink,
            &[Struct::member("drmFormatModifier", "u64")],
        )
        .extensions(&[VK_EXT_IMAGE_DRM_FORMAT_MODIFIER]),
    ),
    Element::Struct(
        Struct::new(
            "DrmFormatModifierProperties2",
            &[
                Struct::member("drmFormatModifier", "u64"),
                Struct::member("drmFormatModifierPlaneCount", "u32"),
                Struct::member("drmFormatModifierTilingFeatures", "VkFormatFeatureFlags2KHR"),
            ],
        )
        .extensions(&[VK_EXT_IMAGE_DRM_FORMAT_MODIFIER])
        .side_extensions(&[VK_KHR_FORMAT_FEATURE_FLAGS_2]),
    ),
    Element::Struct(
        Struct::typed(
            "DrmFormatModifierPropertiesList2",
            "DRM_FORMAT_MODIFIER_PROPERTIES_LIST_2",
            VK_EXT_IMAGE_DRM_FORMAT_MODIFIER.ext_enum(6) as _,
            StructUsage::Sink,
            &[
                Struct::member("drmFormatModifierCount", "u32"),
                Struct::member("pDrmFormatModifierProperties", "*mut VkDrmFormatModifierProperties2EXT"),
            ],
        )
        .extensions(&[VK_EXT_IMAGE_DRM_FORMAT_MODIFIER])
        .side_extensions(&[VK_KHR_FORMAT_FEATURE_FLAGS_2]),
    ),
    Element::Command(
        Command::new(
            "GetImageDrmFormatModifierProperties",
            &[
                ("device", "VkDevice"),
                ("image", "VkImage"),
                ("pProperites", "*mut VkImageDrmFormatModifierPropertiesEXT"),
            ],
        )
        .failable()
        .extension(VK_EXT_IMAGE_DRM_FORMAT_MODIFIER),
    ),
    // VK_EXT_metal_objects
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_EXT_METAL_OBJECTS)),
    Element::Bitmask(
        Bitmask::new(
            "ExportMetalObjectTypeFlags",
            "ExportMetalObjectTypeFlagBits",
            "EXPORT_METAL_OBJECT_TYPE",
            &[
                Bitmask::entry("METAL_DEVICE", 0),
                Bitmask::entry("METAL_COMMAND_QUEUE", 1),
                Bitmask::entry("METAL_BUFFER", 2),
                Bitmask::entry("METAL_TEXTURE", 3),
                Bitmask::entry("METAL_IOSURFACE", 4),
                Bitmask::entry("METAL_SHARED_EVENT", 5),
            ],
        )
        .extension(VK_EXT_METAL_OBJECTS),
    ),
    Element::Struct(
        Struct::typed(
            "ExportMetalObjectCreateInfo",
            "EXPORT_METAL_OBJECT_CREATE_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(0) as _,
            StructUsage::Source,
            &[Struct::member("exportObjectType", "VkExportMetalObjectTypeFlagBitsEXT")],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ExportMetalObjectsInfo",
            "EXPORT_METAL_OBJECTS_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(1) as _,
            StructUsage::Source,
            &[],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ExportMetalDeviceInfo",
            "EXPORT_METAL_DEVICE_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(2) as _,
            StructUsage::Source,
            &[Struct::member(
                "mtlDevice",
                "*mut core::ffi::c_void", /* id<MTLDevice> */
            )],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ExportMetalCommandQueueInfo",
            "EXPORT_METAL_COMMAND_QUEUE_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(3) as _,
            StructUsage::Source,
            &[
                Struct::member("queue", "VkQueue"),
                Struct::member(
                    "mtlCommandQueue",
                    "*mut core::ffi::c_void", /* id<MTLCommandQueue> */
                ),
            ],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ExportMetalBufferInfo",
            "EXPORT_METAL_BUFFER_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(4) as _,
            StructUsage::Source,
            &[
                Struct::member("buffer", "VkBuffer"),
                Struct::member("mtlBuffer", "*mut core::ffi::c_void" /* id<MTLBuffer> */),
            ],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ImportMetalBufferInfo",
            "IMPORT_METAL_BUFFER_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(5) as _,
            StructUsage::Sink,
            &[Struct::member(
                "mtlBuffer",
                "*mut core::ffi::c_void", /* id<MTLBuffer> */
            )],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ExportMetalTextureInfo",
            "EXPORT_METAL_TEXTURE_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(6) as _,
            StructUsage::Source,
            &[
                Struct::member("image", "VkImage"),
                Struct::member("imageView", "VkImageView"),
                Struct::member("bufferView", "VkBufferView"),
                Struct::member("plane", "VkImageAspectFlagBits"),
                Struct::member("mtlTexture", "*mut core::ffi::c_void" /* id<MTLTexture> */),
            ],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ImportMetalTextureInfo",
            "IMPORT_METAL_TEXTURE_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(7) as _,
            StructUsage::Sink,
            &[
                Struct::member("plane", "VkImageAspectFlagBits"),
                Struct::member("mtlTexture", "*mut core::ffi::c_void" /* id<MTLTexture> */),
            ],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ExportMetalIOSurfaceInfo",
            "EXPORT_METAL_IO_SURFACE_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(8) as _,
            StructUsage::Source,
            &[
                Struct::member("image", "VkImage"),
                Struct::member("ioSurface", "*mut core::ffi::c_void" /* IOSurfaceRef */),
            ],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ImportMetalIOSurfaceInfo",
            "IMPORT_METAL_IO_SURFACE_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(9) as _,
            StructUsage::Sink,
            &[Struct::member(
                "ioSurface",
                "*mut core::ffi::c_void", /* IOSurfaceRef */
            )],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ExportMetalSharedEVentInfo",
            "EXPORT_METAL_SHARED_EVENT_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(10) as _,
            StructUsage::Source,
            &[
                Struct::member("semaphore", "VkSemaphore"),
                Struct::member("event", "VkEvent"),
                Struct::member("mtlSharedEvent", "*mut core::ffi::c_void" /* id<MTLSharedEvent> */),
            ],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Struct(
        Struct::typed(
            "ImportMetalSharedEventInfo",
            "IMPORT_METAL_SHARED_EVENT_INFO",
            VK_EXT_METAL_OBJECTS.ext_enum(11) as _,
            StructUsage::Sink,
            &[Struct::member(
                "mtlSharedEvent",
                "*mut core::ffi::c_void", /* id<MTLSharedEvent> */
            )],
        )
        .extensions(&[VK_EXT_METAL_OBJECTS]),
    ),
    Element::Command(
        Command::new(
            "ExportMetalObjects",
            &[
                ("device", "VkDevice"),
                ("pMetalObjectsInfo", "*mut VkExportMetalObjectsInfoEXT"),
            ],
        )
        .extension(VK_EXT_METAL_OBJECTS),
    ),
    // VK_MVK_macos_surface
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_MVK_MACOS_SURFACE)),
    Element::Bitmask(
        Bitmask::new(
            "MacOSSurfaceCreateFlags",
            "MacOSSurfaceCreateFlagBits",
            "MACOS_SURFACE_CREATE",
            &[],
        )
        .extension(VK_MVK_MACOS_SURFACE),
    ),
    Element::Struct(
        Struct::typed(
            "MacOSSurfaceCreateInfo",
            "MACOS_SURFACE_CREATE_INFO",
            VK_MVK_MACOS_SURFACE.ext_enum(0) as _,
            StructUsage::Source,
            &[
                Struct::member("flags", "VkMacOSSurfaceCreateFlagsMVK"),
                Struct::member("pView", "*const core::ffi::c_void"),
            ],
        )
        .extensions(&[VK_MVK_MACOS_SURFACE]),
    ),
    Element::Command(
        Command::new(
            "CreateMacOSSurface",
            &[
                ("instance", "VkInstance"),
                ("pCreateInfo", "*const VkMacOSSurfaceCreateInfoMVK"),
                ("pAllocator", "*const VkAllocationCallbacks"),
                ("pSurface", "*mut VkSurfaceKHR"),
            ],
        )
        .failable()
        .static_callable()
        .extension(VK_MVK_MACOS_SURFACE),
    ),
    // VK_MVK_ios_surface
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_MVK_IOS_SURFACE)),
    Element::Bitmask(
        Bitmask::new(
            "IOSSurfaceCreateFlags",
            "IOSSurfaceCreateFlagBits",
            "IOS_SURFACE_CREATE",
            &[],
        )
        .extension(VK_MVK_IOS_SURFACE),
    ),
    Element::Struct(
        Struct::typed(
            "IOSSurfaceCreateInfo",
            "IOS_SURFACE_CREATE_INFO",
            VK_MVK_IOS_SURFACE.ext_enum(0) as _,
            StructUsage::Source,
            &[
                Struct::member("flags", "VkIOSSurfaceCreateFlagsMVK"),
                Struct::member("pView", "*const core::ffi::c_void"),
            ],
        )
        .extensions(&[VK_MVK_IOS_SURFACE]),
    ),
    Element::Command(
        Command::new(
            "CreateIOSSurface",
            &[
                ("instance", "VkInstance"),
                ("pCreateInfo", "*const VkIOSSurfaceCreateInfoMVK"),
                ("pAllocator", "*const VkAllocationCallbacks"),
                ("pSurface", "*mut VkSurfaceKHR"),
            ],
        )
        .failable()
        .static_callable()
        .extension(VK_MVK_IOS_SURFACE),
    ),
    // VK_EXT_depth_range_unrestricted
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_EXT_DEPTH_RANGE_UNRESTRICTED)),
    // VK_EXT_direct_mode_display
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_EXT_DIRECT_MODE_DISPLAY)),
    Element::Command(
        Command::new(
            "ReleaseDisplay",
            &[("physicalDevice", "VkPhysicalDevice"), ("display", "VkDisplayKHR")],
        )
        .failable()
        .extension(VK_EXT_DIRECT_MODE_DISPLAY),
    ),
    // VK_KHR_display_swapchain
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_KHR_DISPLAY_SWAPCHAIN)),
    Element::Struct(
        Struct::typed(
            "DisplayPresentInfo",
            "DISPLAY_PRESENT_INFO",
            VK_KHR_DISPLAY_SWAPCHAIN.ext_enum(0) as _,
            StructUsage::Source,
            &[
                Struct::member("srcRect", "VkRect2D"),
                Struct::member("dstRect", "VkRect2D"),
                Struct::member("persistent", TY_VK_BOOL),
            ],
        )
        .extensions(&[VK_KHR_DISPLAY_SWAPCHAIN]),
    ),
    Element::Command(
        Command::new(
            "CreateSharedSwapchain",
            &[
                ("device", "VkDevice"),
                ("swapchainCount", "u32"),
                ("pCreateInfos", "*const VkSwapchainCreateInfoKHR"),
                ("pAllocator", "*const VkAllocationCallbacks"),
                ("pSwapchains", "*mut VkSwapchainKHR"),
            ],
        )
        .failable()
        .extension(VK_KHR_DISPLAY_SWAPCHAIN),
    ),
    // VK_AMD_draw_indirect_count
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_DRAW_INDIRECT_COUNT)),
    // VK_EXT_external_memory_dma_buf
    VK_EXT_EXTERNAL_MEMORY_DMA_BUF.header_constants().into_element(),
    Bitmask::extending(
        "ExternalMemoryHandleTypeFlagBits",
        "EXTERNAL_MEMORY_HANDLE_TYPE",
        &[Bitmask::entry("DMA_BUF", 9).extension(VK_EXT_EXTERNAL_MEMORY_DMA_BUF)],
    )
    .extension(VK_KHR_EXTERNAL_MEMORY_CAPABILITIES)
    .into_element(),
    // VK_IMG_filter_cubic
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_IMG_FILTER_CUBIC)),
    Element::Enum(Enum::extending(
        "Filter",
        "FILTER",
        &[Enum::member("CUBIC", VK_IMG_FILTER_CUBIC.ext_enum(0) as _).extension(VK_IMG_FILTER_CUBIC)],
    )),
    Element::Bitmask(Bitmask::extending(
        "FormatFeatureFlagBits",
        "FORMAT_FEATURE",
        &[Bitmask::entry("SAMPLED_IMAGE_FILTER_CUBIC", 13).extension(VK_IMG_FILTER_CUBIC)],
    )),
    // VK_IMG_format_pvrtc
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_IMG_FORMAT_PVRTC)),
    Element::Enum(Enum::extending(
        "Format",
        "FORMAT",
        &[
            Enum::member("PVRTC1_2BPP_UNORM_BLOCK", VK_IMG_FORMAT_PVRTC.ext_enum(0) as _)
                .extension(VK_IMG_FORMAT_PVRTC),
            Enum::member("PVRTC1_4BPP_UNORM_BLOCK", VK_IMG_FORMAT_PVRTC.ext_enum(1) as _)
                .extension(VK_IMG_FORMAT_PVRTC),
            Enum::member("PVRTC2_2BPP_UNORM_BLOCK", VK_IMG_FORMAT_PVRTC.ext_enum(2) as _)
                .extension(VK_IMG_FORMAT_PVRTC),
            Enum::member("PVRTC2_4BPP_UNORM_BLOCK", VK_IMG_FORMAT_PVRTC.ext_enum(3) as _)
                .extension(VK_IMG_FORMAT_PVRTC),
            Enum::member("PVRTC1_2BPP_SRGB_BLOCK", VK_IMG_FORMAT_PVRTC.ext_enum(4) as _).extension(VK_IMG_FORMAT_PVRTC),
            Enum::member("PVRTC1_4BPP_SRGB_BLOCK", VK_IMG_FORMAT_PVRTC.ext_enum(5) as _).extension(VK_IMG_FORMAT_PVRTC),
            Enum::member("PVRTC2_2BPP_SRGB_BLOCK", VK_IMG_FORMAT_PVRTC.ext_enum(6) as _).extension(VK_IMG_FORMAT_PVRTC),
            Enum::member("PVRTC2_4BPP_SRGB_BLOCK", VK_IMG_FORMAT_PVRTC.ext_enum(7) as _).extension(VK_IMG_FORMAT_PVRTC),
        ],
    )),
    // VK_AMD_gcn_shader
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_GCN_SHADER)),
    // VK_NV_geometry_shader_passthrough
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_NV_GEOMETRY_SHADER_PASSTHROUGH)),
    // VK_NV_glsl_shader
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_NV_GLSL_SHADER)),
    Enum::extending_error(&[
        Enum::member("INVALID_SHADER", VK_NV_GLSL_SHADER.ext_enum(0) as _).extension(VK_NV_GLSL_SHADER)
    ])
    .into_element(),
    // VK_AMD_gpu_shader_half_float
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_GPU_SHADER_HALF_FLOAT)),
    // VK_AMD_gpu_shader_int16
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_GPU_SHADER_INT16)),
    // VK_AMD_mixed_attachment_samples
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_MIXED_ATTACHMENT_SAMPLES)),
    // VK_NVX_multiview_per_view_attributes
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_NVX_MULTIVIEW_PER_VIEW_ATTRIBUTES)),
    Element::Bitmask(Bitmask::extending(
        "SubpassDescriptionFlagBits",
        "SUBPASS_DESCRIPTION",
        &[
            Bitmask::entry("PER_VIEW_ATTRIBUTES", 0).extension(VK_NVX_MULTIVIEW_PER_VIEW_ATTRIBUTES),
            Bitmask::entry("PER_VIEW_POSITION_X_ONLY", 1).extension(VK_NVX_MULTIVIEW_PER_VIEW_ATTRIBUTES),
        ],
    )),
    Element::Struct(
        Struct::typed(
            "PhysicalDeviceMultiviewPerViewAttributesProperties",
            "PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_ATTRIBUTES_PROPERTIES",
            VK_NVX_MULTIVIEW_PER_VIEW_ATTRIBUTES.ext_enum(0) as _,
            StructUsage::Sink,
            &[Struct::member("perViewPositionAllComponents", TY_VK_BOOL)],
        )
        .extensions(&[VK_NVX_MULTIVIEW_PER_VIEW_ATTRIBUTES]),
    ),
    // VK_AMD_negative_viewport_height
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_NEGATIVE_VIEWPORT_HEIGHT)),
    // VK_EXT_post_depth_coverage
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_EXT_POST_DEPTH_COVERAGE)),
    // VK_EXT_queue_family_foreign
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_EXT_QUEUE_FAMILY_FOREIGN)),
    // const defined at main
    // VK_NV_sample_mask_override_coverage
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_NV_SAMPLE_MASK_OVERRIDE_COVERAGE)),
    // VK_AMD_shader_ballot
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_SHADER_BALLOT)),
    // VK_AMD_shader_explicit_vertex_parameter
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_SHADER_EXPLICIT_VERTEX_PARAMETER)),
    // VK_AMD_shader_fragment_mask
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_SHADER_FRAGMENT_MASK)),
    // VK_AMD_shader_image_load_store_lod
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_SHADER_IMAGE_LOAD_STORE_LOD)),
    // VK_AMD_shader_trinary_minmax
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_AMD_SHADER_TRINARY_MINMAX)),
    // VK_EXT_swapchain_colorspace
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_EXT_SWAPCHAIN_COLORSPACE)),
    // VK_NV_viewport_array2
    Element::ExtensionHeaderConstants2(ExtensionHeaderConstants2(VK_NV_VIEWPORT_ARRAY2)),
    // VK_KHR_maintenance7
    VK_KHR_MAINTENANCE_7.header_constants().into_element(),
    Enum::new(
        "PhysicalDeviceLayeredApi",
        "PHYSICAL_DEVICE_LAYERED_API",
        &[
            Enum::member("VULKAN", 0).extension(VK_KHR_MAINTENANCE_7),
            Enum::member("D3D12", 1).extension(VK_KHR_MAINTENANCE_7),
            Enum::member("METAL", 2).extension(VK_KHR_MAINTENANCE_7),
            Enum::member("OPENGL", 3).extension(VK_KHR_MAINTENANCE_7),
            Enum::member("OPENGLES", 4).extension(VK_KHR_MAINTENANCE_7),
        ],
    )
    .extension(VK_KHR_MAINTENANCE_7)
    .into_element(),
    Struct::typed(
        "PhysicalDeviceMaintenance7Features",
        "PHYSICAL_DEVICE_MAINTENANCE_7_FEATURES",
        VK_KHR_MAINTENANCE_7.ext_enum(0) as _,
        StructUsage::Both,
        &[Struct::member("maintenance7", TY_VK_BOOL)],
    )
    .extensions(&[VK_KHR_MAINTENANCE_7])
    .into_element(),
    Struct::typed(
        "PhysicalDeviceMaintenance7Properties",
        "PHYSICAL_DEVICE_MAINTENANCE_7_PROPERTIES",
        VK_KHR_MAINTENANCE_7.ext_enum(1) as _,
        StructUsage::Sink,
        &[
            Struct::member("robustFragmentShadingRateAttachmentAccess", TY_VK_BOOL),
            Struct::member("separateDepthStencilAttachmentAccess", TY_VK_BOOL),
            Struct::member("maxDescriptorSetTotalUniformBuffersDynamic", "u32"),
            Struct::member("maxDescriptorSetTotalStorageBuffersDynamic", "u32"),
            Struct::member("maxDescriptorSetTotalBuffersDynamic", "u32"),
            Struct::member("maxDescriptorSetUpdateAfterBindTotalUniformBuffersDynamic", "u32"),
            Struct::member("maxDescriptorSetUpdateAfterBindTotalStorageBuffersDynamic", "u32"),
            Struct::member("maxDescriptorSetUpdateAfterBindTotalBuffersDynamic", "u32"),
        ],
    )
    .extensions(&[VK_KHR_MAINTENANCE_7])
    .into_element(),
    Struct::typed(
        "PhysicalDeviceLayeredApiPropertiesList",
        "PHYSICAL_DEVICE_LAYERED_API_PROPERTIES_LIST",
        VK_KHR_MAINTENANCE_7.ext_enum(2) as _,
        StructUsage::Sink,
        &[
            Struct::member("layeredApiCount", "u32"),
            Struct::member("pLayeredApis", "*mut VkPhysicalDeviceLayeredApiPropertiesKHR"),
        ],
    )
    .extensions(&[VK_KHR_MAINTENANCE_7])
    .into_element(),
    Struct::typed(
        "PhysicalDeviceLayeredApiProperties",
        "PHYSICAL_DEVICE_LAYERED_API_PROPERTIES",
        VK_KHR_MAINTENANCE_7.ext_enum(3) as _,
        StructUsage::Sink,
        &[
            Struct::member("vendorID", "u32"),
            Struct::member("deviceID", "u32"),
            Struct::member("layeredAPI", "VkPhysicalDeviceLayeredApiKHR"),
            Struct::member("deviceName", "crate::FixedCStrBuffer<VK_MAX_PHYSICAL_DEVICE_NAME_SIZE>"),
        ],
    )
    .extensions(&[VK_KHR_MAINTENANCE_7])
    .into_element(),
    Struct::typed(
        "PhysicalDeviceLayeredApiVulkanProperties",
        "PHYSICAL_DEVICE_LAYERED_API_VULKAN_PROPERTIES",
        VK_KHR_MAINTENANCE_7.ext_enum(4) as _,
        StructUsage::Sink,
        &[Struct::member("properties", "VkPhysicalDeviceProperties2")],
    )
    .extensions(&[VK_KHR_MAINTENANCE_7])
    .into_element(),
    // VK_KHR_maintenance8
    VK_KHR_MAINTENANCE_8.header_constants().into_element(),
    Bitmask::new(
        "AccessFlags3",
        "AccessFlagBits3",
        "ACCESS_3",
        &[Bitmask::entry("NONE", 0).extension(VK_KHR_MAINTENANCE_8)],
    )
    .extension(VK_KHR_MAINTENANCE_8)
    .into_element(),
    Bitmask::extending(
        "PipelineCacheCreateFlagBits",
        "PIPELINE_CACHE_CREATE",
        &[Bitmask::entry("INTERNALLY_SYNCHRONIZED_MERGE", 3).extension(VK_KHR_MAINTENANCE_8)],
    )
    .into_element(),
    Struct::typed(
        "PhysicalDeviceMaintenance8Features",
        "PHYSICAL_DEVICE_MAINTENANCE_8_FEATURES",
        VK_KHR_MAINTENANCE_8.ext_enum(0) as _,
        StructUsage::Both,
        &[Struct::member("maintenance8", TY_VK_BOOL)],
    )
    .extensions(&[VK_KHR_MAINTENANCE_8])
    .into_element(),
    Struct::typed(
        "MemoryBarrierAccessFlags3",
        "MEMORY_BARRIER_ACCESS_FLAGS_3",
        VK_KHR_MAINTENANCE_8.ext_enum(2) as _,
        StructUsage::Source,
        &[
            Struct::member("srcAccessMask3", "VkAccessFlags3KHR"),
            Struct::member("dstAccessMask3", "VkAccessFlags3KHR"),
        ],
    )
    .extensions(&[VK_KHR_MAINTENANCE_8])
    .into_element(),
    // VK_KHR_maintenance9
    VK_KHR_MAINTENANCE_9.header_constants().into_element(),
    Enum::new(
        "DefaultVertexAttributeValue",
        "DEFAULT_VERTEX_ATTRIBUTE_VALUE",
        &[
            Enum::member("ZERO_ZERO_ZERO_ZERO", 0).extension(VK_KHR_MAINTENANCE_9),
            Enum::member("ZERO_ZERO_ZERO_ONE", 1).extension(VK_KHR_MAINTENANCE_9),
        ],
    )
    .extension(VK_KHR_MAINTENANCE_9)
    .into_element(),
    Bitmask::extending(
        "DependencyFlagBits",
        "DEPENDENCY",
        &[Bitmask::entry("ASYMMETRIC_EVENT", 6).extension(VK_KHR_MAINTENANCE_9)],
    )
    .into_element(),
    Bitmask::extending(
        "QueryPoolCreateFlagBits",
        "QUERY_POOL_CREATE",
        &[Bitmask::entry("RESET", 0).extension(VK_KHR_MAINTENANCE_9)],
    )
    .into_element(),
    Struct::typed(
        "PhysicalDeviceMaintenance9Features",
        "PHYSICAL_DEVICE_MAINTENANCE_9_FEATURES",
        VK_KHR_MAINTENANCE_9.ext_enum(0) as _,
        StructUsage::Both,
        &[Struct::member("maintenance9", TY_VK_BOOL)],
    )
    .extensions(&[VK_KHR_MAINTENANCE_9])
    .into_element(),
    Struct::typed(
        "PhysicalDeviceMaintenance9Properties",
        "PHYSICAL_DEVICE_MAINTENANCE_9_PROPERTIES",
        VK_KHR_MAINTENANCE_9.ext_enum(1) as _,
        StructUsage::Sink,
        &[
            Struct::member("image2DViewOf3DSparse", TY_VK_BOOL),
            Struct::member("defaultVertexAttributeValue", "VkDefaultVertexAttributeValueKHR"),
        ],
    )
    .extensions(&[VK_KHR_MAINTENANCE_9])
    .into_element(),
    Struct::typed(
        "QueueFamilyOwnershipTransferProperties",
        "QUEUE_FAMILY_OWNERSHIP_TRANSFER_PROPERTIES",
        VK_KHR_MAINTENANCE_9.ext_enum(2) as _,
        StructUsage::Sink,
        &[Struct::member("optimalImageTransferToQueueFamilies", "u32")],
    )
    .extensions(&[VK_KHR_MAINTENANCE_9])
    .into_element(),
    // VK_EXT_full_screen_exclusive
    VK_EXT_FULL_SCREEN_EXCLUSIVE.header_constants().into_element(),
    Enum::extending_error(&[Enum::member(
        "FULL_SCREEN_EXCLUSIVE_MODE_LOST",
        -VK_EXT_FULL_SCREEN_EXCLUSIVE.ext_enum(0) as _,
    )
    .extension(VK_EXT_FULL_SCREEN_EXCLUSIVE)])
    .into_element(),
    Enum::new(
        "FullScreenExclusive",
        "FULL_SCREEN_EXCLUSIVE",
        &[
            Enum::member("DEFAULT", 0).extension(VK_EXT_FULL_SCREEN_EXCLUSIVE),
            Enum::member("ALLOWED", 1).extension(VK_EXT_FULL_SCREEN_EXCLUSIVE),
            Enum::member("DISALLOWED", 2).extension(VK_EXT_FULL_SCREEN_EXCLUSIVE),
            Enum::member("APPLICATION_CONTROLLED", 3).extension(VK_EXT_FULL_SCREEN_EXCLUSIVE),
        ],
    )
    .extension(VK_EXT_FULL_SCREEN_EXCLUSIVE)
    .into_element(),
    Struct::typed(
        "SurfaceFullScreenExclusiveInfo",
        "SURFACE_FULL_SCREEN_EXCLUSIVE_INFO",
        VK_EXT_FULL_SCREEN_EXCLUSIVE.ext_enum(0) as _,
        StructUsage::Both,
        &[Struct::member("fullScreenExclusive", "VkFullScreenExclusiveEXT")],
    )
    .extensions(&[VK_EXT_FULL_SCREEN_EXCLUSIVE])
    .into_element(),
    Struct::typed(
        "SurfaceCapabilitiesFullScreenExclusive",
        "SURFACE_CAPABILITIES_FULL_SCREEN_EXCLUSIVE",
        VK_EXT_FULL_SCREEN_EXCLUSIVE.ext_enum(2) as _,
        StructUsage::Sink,
        &[Struct::member("fullScreenExclusiveSupported", TY_VK_BOOL)],
    )
    .extensions(&[VK_EXT_FULL_SCREEN_EXCLUSIVE])
    .into_element(),
    Command::new(
        "GetPhysicalDeviceSurfacePresentModes2",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("pSurfaceInfo", "*const VkPhysicalDeviceSurfaceInfo2KHR"),
            ("pPresentModeCount", "*mut u32"),
            ("pPresentModes", "*mut VkPresentModeKHR"),
        ],
    )
    .failable()
    .extension(VK_EXT_FULL_SCREEN_EXCLUSIVE)
    .into_element(),
    Command::new(
        "AcquireFullScreenExclusiveMode",
        &[("device", "VkDevice"), ("swapchain", "VkSwapchainKHR")],
    )
    .failable()
    .extension(VK_EXT_FULL_SCREEN_EXCLUSIVE)
    .into_element(),
    Command::new(
        "ReleaseFullScreenExclusiveMode",
        &[("device", "VkDevice"), ("swapchain", "VkSwapchainKHR")],
    )
    .failable()
    .extension(VK_EXT_FULL_SCREEN_EXCLUSIVE)
    .into_element(),
    Struct::typed(
        "SurfaceFullScreenExclusiveWin32Info",
        "SURFACE_FULL_SCREEN_EXCLUSIVE_WIN32_INFO",
        VK_EXT_FULL_SCREEN_EXCLUSIVE.ext_enum(1) as _,
        StructUsage::Source,
        &[Struct::member("hmonitor", "windows::Win32::Graphics::Gdi::HMONITOR")],
    )
    .extensions(&[VK_EXT_FULL_SCREEN_EXCLUSIVE])
    .side_extensions(&[VK_KHR_WIN32_SURFACE])
    .into_element(),
    Command::new(
        "GetDeviceGroupSurfacePresentModes2",
        &[
            ("physicalDevice", "VkPhysicalDevice"),
            ("pSurfaceInfo", "*const VkPhysicalDeviceSurfaceInfo2KHR"),
            ("pModes", "*mut VkDeviceGroupPresentModeFlagsKHR"),
        ],
    )
    .failable()
    .extension(VK_EXT_FULL_SCREEN_EXCLUSIVE)
    .side_extensions(&[VK_KHR_DEVICE_GROUP])
    .into_element(),
    // VK_AMD_shader_info
    VK_AMD_SHADER_INFO.header_constants().into_element(),
    Enum::new(
        "ShaderInfoType",
        "SHADER_INFO_TYPE",
        &[
            Enum::member("STATISTICS", 0).extension(VK_AMD_SHADER_INFO),
            Enum::member("BINARY", 1).extension(VK_AMD_SHADER_INFO),
            Enum::member("DISASSEMBLY", 2).extension(VK_AMD_SHADER_INFO),
        ],
    )
    .extension(VK_AMD_SHADER_INFO)
    .into_element(),
    Struct::new(
        "ShaderResourceUsage",
        &[
            Struct::member("numUsageVgprs", "u32"),
            Struct::member("numUsedSgprs", "u32"),
            Struct::member("ldsSizePerLocalWorkGroup", "u32"),
            Struct::member("ldsUsageSizeInBytes", "usize"),
            Struct::member("scratchMemUsageInBytes", "usize"),
        ],
    )
    .extensions(&[VK_AMD_SHADER_INFO])
    .into_element(),
    Struct::new(
        "ShaderStatisticsInfo",
        &[
            Struct::member("shaderStageMask", "VkShaderStageFlags"),
            Struct::member("resourceUsage", "VkShaderResourceUsageAMD"),
            Struct::member("numPhysicalVgprs", "u32"),
            Struct::member("numPhysicalSgprs", "u32"),
            Struct::member("numAvailableVgprs", "u32"),
            Struct::member("numAvailableSgprs", "u32"),
            Struct::member("computeWorkGroupSize", "[u32; 3]"),
        ],
    )
    .extensions(&[VK_AMD_SHADER_INFO])
    .into_element(),
    Command::new(
        "GetShaderInfo",
        &[
            ("device", "VkDevice"),
            ("pipeline", "VkPipeline"),
            ("shaderStage", "VkShaderStageFlags"),
            ("infoType", "VkShaderInfoTypeAMD"),
            ("pInfoSize", "*mut usize"),
            ("pInfo", "*mut core::ffi::c_void"),
        ],
    )
    .failable()
    .extension(VK_AMD_SHADER_INFO)
    .into_element(),
    // VK_KHR_external_memory_win32
    VK_KHR_EXTERNAL_MEMORY_WIN32.header_constants().into_element(),
    Struct::typed(
        "ImportMemoryWin32HandleInfo",
        "IMPORT_MEMORY_WIN32_HANDLE_INFO",
        VK_KHR_EXTERNAL_MEMORY_WIN32.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("handleType", "VkExternalMemoryHandleTypeFlagsKHR"),
            Struct::member("handle", "windows::Win32::Foundation::HANDLE"),
            Struct::member("name", "windows::core::PCWSTR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_MEMORY_WIN32])
    .into_element(),
    Struct::typed(
        "ExportMemoryWin32HandleInfo",
        "EXPORT_MEMORY_WIN32_HANDLE_INFO",
        VK_KHR_EXTERNAL_MEMORY_WIN32.ext_enum(1) as _,
        StructUsage::Source,
        &[
            Struct::member("pAttributes", "*const windows::Win32::Security::SECURITY_ATTRIBUTES"),
            Struct::member("dwAccess", "u32"),
            Struct::member("name", "windows::core::PCWSTR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_MEMORY_WIN32])
    .into_element(),
    Struct::typed(
        "MemoryWin32HandleProperties",
        "MEMORY_WIN32_HANDLE_PROPERTIES",
        VK_KHR_EXTERNAL_MEMORY_WIN32.ext_enum(2) as _,
        StructUsage::Sink,
        &[Struct::member("memoryTypeBits", "u32")],
    )
    .extensions(&[VK_KHR_EXTERNAL_MEMORY_WIN32])
    .into_element(),
    Struct::typed(
        "MemoryGetWin32HandleInfo",
        "MEMORY_GET_WIN32_HANDLE_INFO",
        VK_KHR_EXTERNAL_MEMORY_WIN32.ext_enum(3) as _,
        StructUsage::Source,
        &[
            Struct::member("memory", "VkDeviceMemory"),
            Struct::member("handleType", "VkExternalMemoryHandleTypeFlagsKHR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_MEMORY_WIN32])
    .into_element(),
    Command::new(
        "GetMemoryWin32Handle",
        &[
            ("device", "VkDevice"),
            ("pGetWin32HandleInfo", "*const VkMemoryGetWin32HandleInfoKHR"),
            ("pHandle", "*mut windows::Win32::Foundation::HANDLE"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_MEMORY_WIN32)
    .into_element(),
    Command::new(
        "GetMemoryWin32HandleProperties",
        &[
            ("device", "VkDevice"),
            ("handleType", "VkExternalMemoryHandleTypeFlagsKHR"),
            ("handle", "windows::Win32::Foundation::HANDLE"),
            ("pMemoryWin32HandleProperties", "*mut VkMemoryWin32HandlePropertiesKHR"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_MEMORY_WIN32)
    .into_element(),
    // VK_KHR_external_memory_fd
    VK_KHR_EXTERNAL_MEMORY_FD.header_constants().into_element(),
    Struct::typed(
        "ImportMemoryFdInfo",
        "IMPORT_MEMORY_FD_INFO",
        VK_KHR_EXTERNAL_MEMORY_FD.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("handleType", "VkExternalMemoryHandleTypeFlagsKHR"),
            Struct::member("fd", "core::ffi::c_int"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_MEMORY_FD])
    .into_element(),
    Struct::typed(
        "MemoryFdProperties",
        "MEMORY_FD_PROPERTIES",
        VK_KHR_EXTERNAL_MEMORY_FD.ext_enum(1) as _,
        StructUsage::Sink,
        &[Struct::member("memoryTypeBits", "u32")],
    )
    .extensions(&[VK_KHR_EXTERNAL_MEMORY_FD])
    .into_element(),
    Struct::typed(
        "MemoryGetFdInfo",
        "MEMORY_GET_FD_INFO",
        VK_KHR_EXTERNAL_MEMORY_FD.ext_enum(2) as _,
        StructUsage::Source,
        &[
            Struct::member("memory", "VkDeviceMemory"),
            Struct::member("handleType", "VkExternalMemoryHandleTypeFlagsKHR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_MEMORY_FD])
    .into_element(),
    Command::new(
        "GetMemoryFd",
        &[
            ("device", "VkDevice"),
            ("pGetFdInfo", "*const VkMemoryGetFdInfoKHR"),
            ("pFd", "*mut core::ffi::c_int"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_MEMORY_FD)
    .into_element(),
    Command::new(
        "GetMemoryFdProperties",
        &[
            ("device", "VkDevice"),
            ("handleType", "VkExternalMemoryHandleTypeFlagsKHR"),
            ("fd", "core::ffi::c_int"),
            ("pMemoryFdProperties", "*mut VkMemoryFdPropertiesKHR"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_MEMORY_FD)
    .into_element(),
    // VK_KHR_external_semaphore_win32
    VK_KHR_EXTERNAL_SEMAPHORE_WIN32.header_constants().into_element(),
    Struct::typed(
        "ImportSemaphoreWin32HandleInfo",
        "IMPORT_SEMAPHORE_WIN32_HANDLE_INFO",
        VK_KHR_EXTERNAL_SEMAPHORE_WIN32.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("semaphore", "VkSemaphore"),
            Struct::member("flags", "VkSemaphoreImportFlagsKHR"),
            Struct::member("handleType", "VkExternalSemaphoreHandleTypeFlagsKHR"),
            Struct::member("handle", "windows::Win32::Foundation::HANDLE"),
            Struct::member("name", "windows::core::PCWSTR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_SEMAPHORE_WIN32])
    .into_element(),
    Struct::typed(
        "ExportSemaphoreWin32HandleInfo",
        "EXPORT_SEMAPHORE_WIN32_HANDLE_INFO",
        VK_KHR_EXTERNAL_SEMAPHORE_WIN32.ext_enum(1) as _,
        StructUsage::Source,
        &[
            Struct::member("pAttributes", "*const windows::Win32::Security::SECURITY_ATTRIBUTES"),
            Struct::member("dwAccess", "u32"),
            Struct::member("name", "windows::core::PCWSTR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_SEMAPHORE_WIN32])
    .into_element(),
    Struct::typed(
        "D3D12FenceSubmitInfo",
        "D3D12_FENCE_SUBMIT_INFO",
        VK_KHR_EXTERNAL_SEMAPHORE_WIN32.ext_enum(2) as _,
        StructUsage::Source,
        &[
            Struct::member("waitSemaphoreValuesCount", "u32"),
            Struct::member("pWaitSemaphoreValues", "*const u64"),
            Struct::member("signalSemaphoreValuesCount", "u32"),
            Struct::member("pSignalSemaphoreValues", "*const u64"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_SEMAPHORE_WIN32])
    .into_element(),
    Struct::typed(
        "SemaphoreGetWin32HandleInfo",
        "SEMAPHORE_GET_WIN32_HANDLE_INFO",
        VK_KHR_EXTERNAL_SEMAPHORE_WIN32.ext_enum(3) as _,
        StructUsage::Source,
        &[
            Struct::member("semaphore", "VkSemaphore"),
            Struct::member("handleType", "VkExternalSemaphoreHandleTypeFlagBitsKHR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_SEMAPHORE_WIN32])
    .into_element(),
    Command::new(
        "ImportSemaphoreWin32Handle",
        &[
            ("device", "VkDevice"),
            (
                "pImportSemaphoreWin32HandleInfo",
                "*const VkImportSemaphoreWin32HandleInfoKHR",
            ),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_SEMAPHORE_WIN32)
    .into_element(),
    Command::new(
        "GetSemaphoreWin32Handle",
        &[
            ("device", "VkDevice"),
            ("pGetWin32HandleInfo", "*const VkSemaphoreGetWin32HandleInfoKHR"),
            ("pHandle", "*mut windows::Win32::Foundation::HANDLE"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_SEMAPHORE_WIN32)
    .into_element(),
    // VK_KHR_external_semaphore_fd
    VK_KHR_EXTERNAL_SEMAPHORE_FD.header_constants().into_element(),
    Struct::typed(
        "ImportSemaphoreFdInfo",
        "IMPORT_SEMAPHORE_FD_INFO",
        VK_KHR_EXTERNAL_SEMAPHORE_FD.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("semaphore", "VkSemaphore"),
            Struct::member("flags", "VkSemaphoreImportFlagsKHR"),
            Struct::member("handleType", "VkExternalSemaphoreHandleTypeFlagsKHR"),
            Struct::member("fd", "core::ffi::c_int"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_SEMAPHORE_FD])
    .into_element(),
    Struct::typed(
        "SemaphoreGetFdInfo",
        "SEMAPHORE_GET_FD_INFO",
        VK_KHR_EXTERNAL_SEMAPHORE_FD.ext_enum(1) as _,
        StructUsage::Source,
        &[
            Struct::member("semaphore", "VkSemaphore"),
            Struct::member("handleType", "VkExternalSemaphoreHandleTypeFlagBitsKHR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_SEMAPHORE_FD])
    .into_element(),
    Command::new(
        "ImportSemaphoreFd",
        &[
            ("device", "VkDevice"),
            ("pImportSemaphoreFdInfo", "*const VkImportSemaphoreFdInfoKHR"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_SEMAPHORE_FD)
    .into_element(),
    Command::new(
        "GetSemaphoreFd",
        &[
            ("device", "VkDevice"),
            ("pGetFdInfo", "*const VkSemaphoreGetFdInfoKHR"),
            ("pFd", "*mut core::ffi::c_int"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_SEMAPHORE_FD)
    .into_element(),
    // VK_KHR_external_fence_win32
    VK_KHR_EXTERNAL_FENCE_WIN32.header_constants().into_element(),
    Struct::typed(
        "ImportFenceWin32HandleInfo",
        "IMPORT_FENCE_WIN32_HANDLE_INFO",
        VK_KHR_EXTERNAL_FENCE_WIN32.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("fence", "VkFence"),
            Struct::member("flags", "VkFenceImportFlagsKHR"),
            Struct::member("handleType", "VkExternalFenceHandleTypeFlagsKHR"),
            Struct::member("handle", "windows::Win32::Foundation::HANDLE"),
            Struct::member("name", "windows::core::PCWSTR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_FENCE_WIN32])
    .into_element(),
    Struct::typed(
        "ExportFenceWin32HandleInfo",
        "EXPORT_FENCE_WIN32_HANDLE_INFO",
        VK_KHR_EXTERNAL_FENCE_WIN32.ext_enum(1) as _,
        StructUsage::Source,
        &[
            Struct::member("pAttributes", "*const windows::Win32::Security::SECURITY_ATTRIBUTES"),
            Struct::member("dwAccess", "u32"),
            Struct::member("name", "windows::core::PCWSTR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_FENCE_WIN32])
    .into_element(),
    Struct::typed(
        "FenceGetWin32HandleInfo",
        "FENCE_GET_WIN32_HANDLE_INFO",
        VK_KHR_EXTERNAL_FENCE_WIN32.ext_enum(2) as _,
        StructUsage::Source,
        &[
            Struct::member("fence", "VkFence"),
            Struct::member("handleType", "VkExternalFenceHandleTypeFlagsKHR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_FENCE_WIN32])
    .into_element(),
    Command::new(
        "ImportFenceWin32Handle",
        &[
            ("device", "VkDevice"),
            ("pImportFenceWin32HandleInfo", "*const VkImportFenceWin32HandleInfoKHR"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_FENCE_WIN32)
    .into_element(),
    Command::new(
        "GetFenceWin32Handle",
        &[
            ("device", "VkDevice"),
            ("pGetWin32HandleInfo", "*const VkFenceGetWin32HandleInfoKHR"),
            ("pHandle", "*mut windows::Win32::Foundation::HANDLE"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_FENCE_WIN32)
    .into_element(),
    // VK_KHR_external_fence_fd
    VK_KHR_EXTERNAL_FENCE_FD.header_constants().into_element(),
    Struct::typed(
        "ImportFenceFdInfo",
        "IMPORT_FENCE_FD_INFO",
        VK_KHR_EXTERNAL_FENCE_FD.ext_enum(0) as _,
        StructUsage::Source,
        &[
            Struct::member("fence", "VkFence"),
            Struct::member("flags", "VkFenceImportFlagsKHR"),
            Struct::member("handleType", "VkExternalFenceHandleTypeFlagsKHR"),
            Struct::member("fd", "core::ffi::c_int"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_FENCE_FD])
    .into_element(),
    Struct::typed(
        "FenceGetFdInfo",
        "FENCE_GET_FD_INFO",
        VK_KHR_EXTERNAL_FENCE_FD.ext_enum(1) as _,
        StructUsage::Source,
        &[
            Struct::member("fence", "VkFence"),
            Struct::member("handleType", "VkExternalFenceHandleTypeFlagsKHR"),
        ],
    )
    .extensions(&[VK_KHR_EXTERNAL_FENCE_FD])
    .into_element(),
    Command::new(
        "ImportFenceFd",
        &[
            ("device", "VkDevice"),
            ("pImportFenceFdInfo", "*const VkImportFenceFdInfoKHR"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_FENCE_FD)
    .into_element(),
    Command::new(
        "GetFenceFd",
        &[
            ("device", "VkDevice"),
            ("pGetFdInfo", "*const VkFenceGetFdInfoKHR"),
            ("pFd", "*mut core::ffi::c_int"),
        ],
    )
    .failable()
    .extension(VK_KHR_EXTERNAL_FENCE_FD)
    .into_element(),
];
