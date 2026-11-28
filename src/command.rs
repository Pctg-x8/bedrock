//! Vulkan Commands
use bedrock_vk::{self as brvk, TypedVulkanStructure, VkRawHandle};

use crate::{error::translate_vk_result, *};
use derives::implements;

#[derive(VkHandle, VkObject)]
#[VkObject(type = brvk::VkCommandPool::OBJECT_TYPE)]
pub struct CommandPoolObject<Device: VkHandle<Handle = brvk::VkDevice>>(
    pub(crate) brvk::VkCommandPool,
    pub(crate) Device,
);
#[implements]
impl<Device: VkHandle<Handle = brvk::VkDevice>> Drop for CommandPoolObject<Device> {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe {
            crate::vkfn_wrapper::destroy_command_pool(
                self.device_transparent_ref(),
                VkHandleRefMut::dangling(self.0),
                None,
            );
        }
    }
}
unsafe impl<Device: VkHandle<Handle = brvk::VkDevice> + Sync> Sync for CommandPoolObject<Device> {}
unsafe impl<Device: VkHandle<Handle = brvk::VkDevice> + Send> Send for CommandPoolObject<Device> {}
impl<Device: VkHandle<Handle = brvk::VkDevice>> DeviceChildHandle for CommandPoolObject<Device> {
    #[inline(always)]
    fn device_handle(&self) -> brvk::VkDevice {
        self.1.native_ptr()
    }
}
impl<Device: crate::Device> DeviceChild for CommandPoolObject<Device> {
    type ConcreteDevice = Device;

    #[inline(always)]
    fn device(&self) -> &Self::ConcreteDevice {
        &self.1
    }
}
impl<Device: crate::Device> CommandPool for CommandPoolObject<Device> {}
impl<Device: crate::Device> CommandPoolMut for CommandPoolObject<Device> {}
impl<Device: VkHandle<Handle = brvk::VkDevice>> CommandPoolObject<Device> {
    /// Constructs from raw values
    /// # Safety
    /// the resource must be created from the device and not freed anywhere
    pub const unsafe fn manage(handle: brvk::VkCommandPool, parent: Device) -> Self {
        Self(handle, parent)
    }

    /// Purges the construct (Drop will not be called for this resource)
    pub const fn unmanage(self) -> (brvk::VkCommandPool, Device) {
        let h = self.0;
        let p = unsafe { core::ptr::read(&self.1) };
        core::mem::forget(self);

        (h, p)
    }
}
impl<Device: VkHandle<Handle = brvk::VkDevice> + Clone> CommandPoolObject<&'_ Device> {
    /// Owning parent object by cloning it.
    #[inline(always)]
    pub fn clone_parent(self) -> CommandPoolObject<Device> {
        let r = CommandPoolObject(self.0, self.1.clone());
        core::mem::forget(self);

        r
    }
}
impl<Device: crate::Device> CommandPoolObject<Device> {
    /// Create a new command pool object
    /// # Failures
    /// On failure, this command returns
    ///
    /// * [`brvk::VK_ERROR_OUT_OF_HOST_MEMORY`]
    /// * [`brvk::VK_ERROR_OUT_OF_DEVICE_MEMORY`]
    #[implements]
    #[inline]
    pub fn new(device: Device, info: &CommandPoolCreateInfo) -> crate::Result<Self> {
        let h = device.new_command_pool_raw(info, None)?;

        Ok(unsafe { Self::manage(h, device) })
    }
}

/// Opaque handle to a command buffer object
#[repr(transparent)]
#[derive(VkHandle, VkObject)]
#[VkObject(type = brvk::VkCommandBuffer::OBJECT_TYPE)]
pub struct CommandBufferObject<Device>(brvk::VkCommandBuffer, core::marker::PhantomData<Device>);
impl<Device> Clone for CommandBufferObject<Device> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<Device> Copy for CommandBufferObject<Device> {}
unsafe impl<Device: Sync> Sync for CommandBufferObject<Device> {}
unsafe impl<Device: Send> Send for CommandBufferObject<Device> {}
impl<Device> CommandBuffer for CommandBufferObject<Device> {}
impl<Device> CommandBufferMut for CommandBufferObject<Device> {}
impl<Device: VkHandle<Handle = brvk::VkDevice>> CommandBufferObject<Device> {
    /// Allocate command buffers from an existing command pool
    /// # Failures
    /// On failure, this command returns
    ///
    /// * `brvk::VK_ERROR_OUT_OF_HOST_MEMORY`
    /// * `brvk::VK_ERROR_OUT_OF_DEVICE_MEMORY`
    #[implements("alloc")]
    #[inline]
    pub fn alloc(device: Device, info: &CommandBufferAllocateInfo) -> crate::Result<Vec<Self>> {
        let mut hs = crate::alloc::reserve(info.0.commandBufferCount as _);
        unsafe {
            crate::vkfn_wrapper::allocate_command_buffers(
                device.as_transparent_ref(),
                info,
                core::mem::transmute::<
                    &mut [core::mem::MaybeUninit<Self>],
                    &mut [core::mem::MaybeUninit<brvk::VkCommandBuffer>],
                >(hs.spare_capacity_mut()),
            )?;
            hs.set_len(info.0.commandBufferCount as _);
        }

        Ok(hs)
    }

    /// Allocate a static amount of command buffers from an existing command pool
    /// # Failures
    /// On failure, this command returns
    ///
    /// * `brvk::VK_ERROR_OUT_OF_HOST_MEMORY`
    /// * `brvk::VK_ERROR_OUT_OF_DEVICE_MEMORY`
    #[implements]
    #[inline]
    pub fn alloc_array<const N: usize>(
        device: Device,
        info: &CommandBufferFixedCountAllocateInfo<'_, N>,
    ) -> crate::Result<[Self; N]> {
        let mut hs = [core::mem::MaybeUninit::uninit(); N];
        unsafe {
            crate::vkfn_wrapper::allocate_command_buffers(
                device.as_transparent_ref(),
                core::mem::transmute::<&CommandBufferFixedCountAllocateInfo<N>, &CommandBufferAllocateInfo>(info),
                core::mem::transmute::<
                    &mut [core::mem::MaybeUninit<Self>],
                    &mut [core::mem::MaybeUninit<brvk::VkCommandBuffer>],
                >(&mut hs),
            )?;
        }

        Ok(core::array::from_fn(|n| unsafe { hs[n].assume_init() }))
    }
}
impl<Device: Clone> CommandBufferObject<&'_ Device> {
    /// clones internally-referenced parent object
    pub const fn clone_parent(&self) -> CommandBufferObject<Device> {
        CommandBufferObject(self.0, core::marker::PhantomData)
    }
}

#[repr(transparent)]
#[derive(Clone)]
pub struct CommandPoolCreateInfo(brvk::VkCommandPoolCreateInfo);
impl CommandPoolCreateInfo {
    pub const fn new(queue_family_index: u32) -> Self {
        Self(brvk::VkCommandPoolCreateInfo {
            sType: brvk::VkCommandPoolCreateInfo::TYPE,
            pNext: core::ptr::null(),
            flags: 0,
            queueFamilyIndex: queue_family_index,
        })
    }

    /// # Safety
    ///
    /// `raw` must be a valid [`brvk::VkCommandPoolCreateInfo`] struct.
    pub const unsafe fn from_raw(raw: brvk::VkCommandPoolCreateInfo) -> Self {
        Self(raw)
    }

    pub const fn into_raw(self) -> brvk::VkCommandPoolCreateInfo {
        self.0
    }

    pub const fn transient(mut self) -> Self {
        self.0.flags |= brvk::VK_COMMAND_POOL_CREATE_TRANSIENT_BIT;
        self
    }

    pub const fn individual_resettable(mut self) -> Self {
        self.0.flags |= brvk::VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
        self
    }
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CommandBufferLevel {
    Primary = brvk::VK_COMMAND_BUFFER_LEVEL_PRIMARY,
    Secondary = brvk::VK_COMMAND_BUFFER_LEVEL_SECONDARY,
}

/// Bitmask controlling behavior of a command pool reset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[bitflags_newtype]
pub struct CommandPoolResetFlags(brvk::VkCommandPoolResetFlags);
impl CommandPoolResetFlags {
    /// Empty bits.
    pub const EMPTY: Self = Self(0);

    /// Resetting a command pool recycles all of the resources from the command pool back to the system.
    pub const RELEASE_RESOURCES: Self = Self(brvk::VK_COMMAND_POOL_RESET_RELEASE_RESOURCES_BIT);
}

#[repr(transparent)]
#[derive(Clone)]
pub struct CommandBufferAllocateInfo<'r>(
    pub(crate) brvk::VkCommandBufferAllocateInfo,
    core::marker::PhantomData<&'r mut dyn VkHandleMut<Handle = brvk::VkCommandPool>>,
);
impl<'r> CommandBufferAllocateInfo<'r> {
    #[inline(always)]
    pub fn new(
        command_pool: &'r mut (impl VkHandleMut<Handle = brvk::VkCommandPool> + ?Sized),
        count: u32,
        level: CommandBufferLevel,
    ) -> Self {
        Self(
            brvk::VkCommandBufferAllocateInfo {
                sType: brvk::VkCommandBufferAllocateInfo::TYPE,
                pNext: core::ptr::null(),
                commandPool: command_pool.native_ptr_mut(),
                level: level as _,
                commandBufferCount: count,
            },
            core::marker::PhantomData,
        )
    }

    /// # Safety
    ///
    /// `raw` must be a valid [`brvk::VkCommandBufferAllocateInfo`] struct.
    pub const unsafe fn from_raw(raw: brvk::VkCommandBufferAllocateInfo) -> Self {
        Self(raw, core::marker::PhantomData)
    }

    pub const fn into_raw(self) -> brvk::VkCommandBufferAllocateInfo {
        self.0
    }
}

#[repr(transparent)]
#[derive(Clone)]
pub struct CommandBufferFixedCountAllocateInfo<'r, const N: usize>(
    brvk::VkCommandBufferAllocateInfo,
    core::marker::PhantomData<&'r mut dyn VkHandleMut<Handle = brvk::VkCommandPool>>,
);
impl<'r, const N: usize> CommandBufferFixedCountAllocateInfo<'r, N> {
    #[inline(always)]
    pub fn new(
        command_pool: &'r mut (impl VkHandleMut<Handle = brvk::VkCommandPool> + ?Sized),
        level: CommandBufferLevel,
    ) -> Self {
        assert!(N <= u32::MAX as usize, "too many command buffers will be allocated");

        Self(
            brvk::VkCommandBufferAllocateInfo {
                sType: brvk::VkCommandBufferAllocateInfo::TYPE,
                pNext: core::ptr::null(),
                commandPool: command_pool.native_ptr_mut(),
                level: level as _,
                commandBufferCount: N as _,
            },
            core::marker::PhantomData,
        )
    }
}

pub trait CommandPool: VkHandle<Handle = brvk::VkCommandPool> + DeviceChild {}
DerefContainerBracketImpl!(for CommandPool {});
GuardsImpl!(for CommandPool {});

pub trait CommandPoolMut: CommandPool + VkHandleMut {
    /// Resets a command pool
    /// # Safety
    /// Application cannot use command buffers after this call
    /// # Failures
    /// On failure, this command returns
    ///
    /// * `brvk::VK_ERROR_OUT_OF_HOST_MEMORY`
    /// * `brvk::VK_ERROR_OUT_OF_DEVICE_MEMORY`
    #[implements]
    #[inline(always)]
    unsafe fn reset(&mut self, flags: CommandPoolResetFlags) -> crate::Result<()> {
        unsafe {
            crate::vkfn_wrapper::reset_command_pool(
                self.device_transparent_ref(),
                VkHandleRefMut::dangling(self.native_ptr()),
                flags,
            )
        }
    }

    /// Free command buffers
    /// # Safety
    /// Application cannot use passed command buffers after this call
    #[implements]
    #[inline(always)]
    unsafe fn free(&mut self, buffers: &[VkHandleRefMut<brvk::VkCommandBuffer>]) {
        unsafe {
            crate::vkfn_wrapper::free_command_buffers(
                self.device_transparent_ref(),
                VkHandleRefMut::dangling(self.native_ptr()),
                buffers,
            )
        }
    }

    /// Trim a command pool
    #[implements("VK_KHR_maintenance1")]
    fn trim_khr(&mut self, flags: CommandPoolTrimFlags)
    where
        Self::ConcreteDevice: DeviceMaintenance1Extension,
    {
        unsafe {
            self.device().trim_command_pool_khr_fn().0(self.device_handle(), self.native_ptr_mut(), flags.bits());
        }
    }

    /// Trim a command pool
    #[implements("Allow1_1APIs")]
    #[inline(always)]
    fn trim(&mut self, flags: CommandPoolTrimFlags) {
        unsafe {
            crate::vkfn_wrapper::trim_command_pool(
                self.device_transparent_ref(),
                VkHandleRefMut::dangling(self.native_ptr()),
                flags,
            );
        }
    }
}
DerefContainerBracketImpl!(for mut CommandPoolMut {});
GuardsImpl!(for mut CommandPoolMut {});

#[cfg(feature = "VK_KHR_maintenance1")]
#[derive(Clone, Copy, Debug)]
#[bitflags_newtype]
pub struct CommandPoolTrimFlags(brvk::VkCommandPoolTrimFlagsKHR);
#[cfg(feature = "VK_KHR_maintenance1")]
impl CommandPoolTrimFlags {
    pub const EMPTY: Self = Self(0);
}

#[repr(transparent)]
#[derive(Clone)]
pub struct CommandBufferBeginInfo<'d>(
    brvk::VkCommandBufferBeginInfo,
    core::marker::PhantomData<Option<&'d CommandBufferInheritanceInfo<'d>>>,
);
impl<'d> CommandBufferBeginInfo<'d> {
    pub const fn new() -> Self {
        Self(
            brvk::VkCommandBufferBeginInfo {
                sType: brvk::VkCommandBufferBeginInfo::TYPE,
                pNext: core::ptr::null(),
                flags: 0,
                pInheritanceInfo: core::ptr::null(),
            },
            core::marker::PhantomData,
        )
    }

    /// # Safety
    ///
    /// `raw` must be a valid [`brvk::VkCommandBufferBeginInfo`] struct.
    pub const unsafe fn from_raw(raw: brvk::VkCommandBufferBeginInfo) -> Self {
        Self(raw, core::marker::PhantomData)
    }

    pub const fn into_raw(self) -> brvk::VkCommandBufferBeginInfo {
        self.0
    }

    pub const fn as_raw_ref(&self) -> &brvk::VkCommandBufferBeginInfo {
        &self.0
    }

    pub const fn onetime_submit(mut self) -> Self {
        self.0.flags |= brvk::VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
        self
    }

    pub const fn renderpass_continue(mut self) -> Self {
        self.0.flags |= brvk::VK_COMMAND_BUFFER_USAGE_RENDER_PASS_CONTINUE_BIT;
        self
    }

    pub const fn simultaneous_use(mut self) -> Self {
        self.0.flags |= brvk::VK_COMMAND_BUFFER_USAGE_SIMULTANEOUS_USE_BIT;
        self
    }

    pub const fn with_inheritance_info(mut self, info: &'d CommandBufferInheritanceInfo<'d>) -> Self {
        self.0.pInheritanceInfo = info as *const _ as _;
        self
    }
}

#[repr(transparent)]
#[derive(Clone)]
pub struct CommandBufferInheritanceInfo<'d>(
    brvk::VkCommandBufferInheritanceInfo,
    #[allow(clippy::type_complexity)]
    core::marker::PhantomData<(
        Option<&'d dyn VkHandle<Handle = brvk::VkRenderPass>>,
        Option<&'d dyn VkHandle<Handle = brvk::VkFramebuffer>>,
    )>,
);
impl<'d> CommandBufferInheritanceInfo<'d> {
    pub const fn new() -> Self {
        CommandBufferInheritanceInfo(
            brvk::VkCommandBufferInheritanceInfo {
                sType: brvk::VkCommandBufferInheritanceInfo::TYPE,
                pNext: core::ptr::null(),
                renderPass: None,
                subpass: 0,
                framebuffer: None,
                occlusionQueryEnable: false as _,
                queryFlags: 0,
                pipelineStatistics: 0,
            },
            core::marker::PhantomData,
        )
    }

    #[inline]
    pub fn of_rendering(
        render_pass: SubpassRef<'d, impl VkHandle<Handle = brvk::VkRenderPass> + ?Sized>,
        framebuffer: Option<&'d (impl VkHandle<Handle = brvk::VkFramebuffer> + ?Sized)>,
    ) -> Self {
        Self::new().rendering(render_pass, framebuffer)
    }

    #[inline]
    pub fn rendering(
        mut self,
        render_pass: SubpassRef<'d, impl VkHandle<Handle = brvk::VkRenderPass> + ?Sized>,
        framebuffer: Option<&'d (impl VkHandle<Handle = brvk::VkFramebuffer> + ?Sized)>,
    ) -> Self {
        self.0.renderPass = Some(render_pass.0.native_ptr());
        self.0.subpass = render_pass.1;
        self.0.framebuffer = framebuffer.map(VkHandle::native_ptr);
        self
    }

    pub const fn occlusion_query(mut self, q: OcclusionQuery) -> Self {
        self.0.occlusionQueryEnable = match q {
            OcclusionQuery::Disable => false as _,
            _ => true as _,
        };
        self.0.queryFlags = match q {
            OcclusionQuery::Precise => brvk::VK_QUERY_CONTROL_PRECISE_BIT,
            _ => 0,
        };
        self
    }

    pub const fn pipeline_statistics(mut self, stats: QueryPipelineStatisticFlags) -> Self {
        self.0.pipelineStatistics = stats.0;
        self
    }
}

pub trait CommandBuffer: VkHandle<Handle = brvk::VkCommandBuffer> {}
DerefContainerBracketImpl!(for CommandBuffer {});
GuardsImpl!(for CommandBuffer {});

pub trait CommandBufferMut: CommandBuffer + VkHandleMut {
    /// Start recording a command buffer
    /// # Failures
    /// On failure, this command returns
    ///
    /// * [`brvk::VK_ERROR_OUT_OF_HOST_MEMORY`]
    /// * [`brvk::VK_ERROR_OUT_OF_DEVICE_MEMORY`]
    ///
    /// # Safety
    /// The `CommandPool` that this commandBuffer was allocated from must be externally synchronized.
    #[implements]
    unsafe fn begin<'d>(&'d mut self, info: &CommandBufferBeginInfo) -> crate::Result<CmdRecord<'d>> {
        unsafe {
            crate::vkfn_wrapper::begin_command_buffer(self.as_transparent_ref_mut(), info)?;
        }

        Ok(CmdRecord {
            ptr: self.as_transparent_ref_mut(),
        })
    }

    /// Reset a command buffer to the initial state
    /// # Failures
    /// On failure, this command returns
    ///
    /// * [`brvk::VK_ERROR_OUT_OF_DEVICE_MEMORY`]
    ///
    /// # Safety
    /// The `CommandPool` that this commandBuffer was allocated from must be externally synchronized.
    #[implements]
    #[inline]
    unsafe fn reset(&mut self, flags: brvk::VkCommandBufferResetFlags) -> crate::Result<()> {
        translate_vk_result(unsafe { brvk::fns::reset_command_buffer(self.native_ptr_mut(), flags) })?;

        Ok(())
    }

    /// Locking CommandBuffer with CommandPool to satisfy externally synchronization restriction.
    /// # Safety
    /// This command buffer must be allocated from `pool`.
    unsafe fn synchronize_with<'p, 'b: 'p>(
        &'b mut self,
        pool: &'p mut (impl VkHandleMut<Handle = brvk::VkCommandPool> + ?Sized),
    ) -> SynchronizedCommandBuffer<'p, 'b> {
        SynchronizedCommandBuffer {
            _pool: pool.as_transparent_ref_mut(),
            buffer: self.as_transparent_ref_mut(),
        }
    }
}
DerefContainerBracketImpl!(for mut CommandBufferMut {});
GuardsImpl!(for mut CommandBufferMut {});

pub struct SynchronizedCommandBuffer<'p, 'b: 'p> {
    _pool: VkHandleRefMut<'p, brvk::VkCommandPool>,
    #[cfg_attr(not(feature = "Implements"), allow(dead_code))]
    buffer: VkHandleRefMut<'b, brvk::VkCommandBuffer>,
}
#[implements]
impl<'p, 'b: 'p> SynchronizedCommandBuffer<'p, 'b> {
    /// Constructs the synchronized binding.
    ///
    /// # Safety
    ///
    /// `buffer` must be created from `pool`.
    pub const unsafe fn new_unchecked(
        pool: VkHandleRefMut<'p, brvk::VkCommandPool>,
        buffer: VkHandleRefMut<'b, brvk::VkCommandBuffer>,
    ) -> Self {
        Self { _pool: pool, buffer }
    }

    /// Start recording a command buffer
    /// # Failures
    /// On failure, this command returns
    ///
    /// * [`brvk::VK_ERROR_OUT_OF_HOST_MEMORY`]
    /// * [`brvk::VK_ERROR_OUT_OF_DEVICE_MEMORY`]
    #[inline(always)]
    pub fn begin(&'b mut self, info: &CommandBufferBeginInfo) -> crate::Result<CmdRecord<'b>> {
        unsafe {
            crate::vkfn_wrapper::begin_command_buffer(self.buffer.as_transparent_ref_mut(), info)?;
        }

        Ok(CmdRecord {
            ptr: self.buffer.as_transparent_ref_mut(),
        })
    }

    /// Reset a command buffer to the initial state
    /// # Failures
    /// On failure, this command returns
    ///
    /// * [`brvk::VK_ERROR_OUT_OF_DEVICE_MEMORY`]
    #[inline(always)]
    pub fn reset(&mut self, flags: brvk::VkCommandBufferResetFlags) -> crate::Result<()> {
        translate_vk_result(unsafe { brvk::fns::reset_command_buffer(self.buffer.native_ptr_mut(), flags) })?;

        Ok(())
    }
}

/// The recording state of command buffers
#[must_use = "CmdRecord must be consumed by end() (not closed automatically by drop!)"]
pub struct CmdRecord<'d> {
    ptr: VkHandleRefMut<'d, brvk::VkCommandBuffer>,
}
impl<'d> CmdRecord<'d> {
    pub const fn new(ptr: VkHandleRefMut<'d, brvk::VkCommandBuffer>) -> Self {
        Self { ptr }
    }

    #[inline(always)]
    pub const fn raw_command_buffer_handle_mut(&mut self) -> &mut VkHandleRefMut<'d, brvk::VkCommandBuffer> {
        &mut self.ptr
    }
}

/// Common Commands: End Recording
#[implements]
impl<'d> CmdRecord<'d> {
    /// Finish recording a command buffer
    #[inline(always)]
    pub fn end(self) -> crate::Result<()> {
        unsafe { crate::vkfn_wrapper::end_command_buffer(self.ptr) }
    }
}

/// Specify how commands in the first subpass of a render pass are provided2
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubpassContents {
    /// The contents of the subpass will be recorded inline the primary command buffer
    Inline = brvk::VK_SUBPASS_CONTENTS_INLINE,
    /// The contents are recorded in secondary command buffers that will be called from the primary command buffer
    SecondaryCommandBuffers = brvk::VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS,
}

/// Specify the bind point of a pipeline object to a command buffer
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineBindPoint {
    /// Binding as a graphics pipeline
    Graphics = brvk::VK_PIPELINE_BIND_POINT_GRAPHICS,
    /// Binding as a compute pipeline
    Compute = brvk::VK_PIPELINE_BIND_POINT_COMPUTE,
}

/// Graphics Commands: Manipulating with Render Passes
#[implements]
impl<'d> CmdRecord<'d> {
    /// Begin a new render pass
    #[inline]
    pub fn begin_render_pass(mut self, info: &crate::RenderPassBeginInfo, contents: SubpassContents) -> Self {
        unsafe {
            brvk::fns::cmd_begin_render_pass(self.ptr.native_ptr_mut(), info.as_ref(), contents as _);
        }

        self
    }

    /// Transition to the next subpass of a render pass
    #[inline]
    pub fn next_subpass(mut self, contents: SubpassContents) -> Self {
        unsafe {
            brvk::fns::cmd_next_subpass(self.ptr.native_ptr_mut(), contents as _);
        }

        self
    }

    /// End the current render pass
    #[inline]
    pub fn end_render_pass(mut self) -> Self {
        unsafe { brvk::fns::cmd_end_render_pass(self.ptr.native_ptr_mut()) };

        self
    }

    #[cfg(feature = "VK_KHR_create_renderpass2")]
    #[inline(always)]
    pub fn begin_render_pass2_khr(
        mut self,
        fn_provider: &(impl DeviceCreateRenderPass2Extension + ?Sized),
        begin_info: &RenderPassBeginInfo,
        subpass_begin_info: &SubpassBeginInfo,
    ) -> Self {
        unsafe {
            fn_provider.cmd_begin_render_pass2_khr(&mut self.ptr, begin_info, subpass_begin_info);
        }

        self
    }

    #[cfg(feature = "Allow1_2APIs")]
    #[inline]
    pub fn begin_render_pass2(
        mut self,
        begin_info: &RenderPassBeginInfo,
        subpass_begin_info: &SubpassBeginInfo,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_begin_render_pass2(
                self.ptr.native_ptr_mut(),
                begin_info as *const _ as _,
                subpass_begin_info as *const _ as _,
            );
        }

        self
    }

    #[cfg(feature = "VK_KHR_create_renderpass2")]
    #[inline(always)]
    pub fn next_subpass2_khr(
        mut self,
        fn_provider: &(impl DeviceCreateRenderPass2Extension + ?Sized),
        subpass_begin_info: &SubpassBeginInfo,
        subpass_end_info: &SubpassEndInfo,
    ) -> Self {
        unsafe {
            fn_provider.cmd_next_subpass2_khr(&mut self.ptr, subpass_begin_info, subpass_end_info);
        }

        self
    }

    #[cfg(feature = "Allow1_2APIs")]
    #[inline]
    pub fn next_subpass2(mut self, subpass_begin_info: &SubpassBeginInfo, subpass_end_info: &SubpassEndInfo) -> Self {
        unsafe {
            brvk::fns::cmd_next_subpass2(
                self.ptr.native_ptr_mut(),
                subpass_begin_info as *const _ as _,
                subpass_end_info as *const _ as _,
            );
        }

        self
    }

    #[cfg(feature = "VK_KHR_create_renderpass2")]
    #[inline(always)]
    pub fn end_render_pass2_khr(
        mut self,
        fn_provider: &(impl DeviceCreateRenderPass2Extension + ?Sized),
        subpass_end_info: &SubpassEndInfo,
    ) -> Self {
        unsafe {
            fn_provider.cmd_end_render_pass2_khr(&mut self.ptr, subpass_end_info);
        }

        self
    }

    #[cfg(feature = "Allow1_2APIs")]
    #[inline]
    pub fn end_render_pass2(mut self, subpass_end_info: &SubpassEndInfo) -> Self {
        unsafe {
            brvk::fns::cmd_end_render_pass2(self.ptr.native_ptr_mut(), core::mem::transmute(&subpass_end_info));
        }

        self
    }
}

/// Graphics/Compute Commands: Pipeline Setup
#[implements]
impl<'d> CmdRecord<'d> {
    /// Bind a pipeline object to a command buffer
    #[inline(always)]
    pub fn bind_pipeline(
        mut self,
        bind_point: PipelineBindPoint,
        pipeline: &(impl VkHandle<Handle = brvk::VkPipeline> + ?Sized),
    ) -> Self {
        unsafe {
            brvk::fns::cmd_bind_pipeline(self.ptr.native_ptr_mut(), bind_point as _, pipeline.native_ptr());
        }
        self
    }

    /// Binds descriptor sets to a command buffer
    #[inline(always)]
    pub fn bind_descriptor_sets(
        mut self,
        bind_point: PipelineBindPoint,
        pipeline_layout: &(impl VkHandle<Handle = brvk::VkPipelineLayout> + ?Sized),
        first: u32,
        descriptor_sets: &[DescriptorSet],
        dynamic_offsets: &[u32],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_bind_descriptor_sets(
                self.ptr.native_ptr_mut(),
                bind_point as _,
                pipeline_layout.native_ptr(),
                first,
                descriptor_sets.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(descriptor_sets) as _,
                dynamic_offsets.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(dynamic_offsets),
            );
        }

        self
    }

    /// Update the value of push constant
    #[inline(always)]
    pub fn push_constant<T>(
        mut self,
        pipeline_layout: &(impl VkHandle<Handle = brvk::VkPipelineLayout> + ?Sized),
        stage: brvk::VkShaderStageFlags,
        offset: u32,
        value: &T,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_push_constants(
                self.ptr.native_ptr_mut(),
                pipeline_layout.native_ptr(),
                stage,
                offset,
                core::mem::size_of::<T>() as _,
                value as *const T as *const _,
            );
        }
        self
    }

    /// Update the values of push constant
    #[inline(always)]
    pub fn push_constant_slice<T>(
        mut self,
        pipeline_layout: &(impl VkHandle<Handle = brvk::VkPipelineLayout> + ?Sized),
        stage: brvk::VkShaderStageFlags,
        offset: u32,
        values: &[T],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_push_constants(
                self.ptr.native_ptr_mut(),
                pipeline_layout.native_ptr(),
                stage,
                offset,
                size_of_val(values) as _,
                values.as_ptr() as *const _,
            );
        }
        self
    }

    /// Push descriptor updates into a command buffer
    ///
    /// # Safety
    ///
    /// passed `writes` must have valid [`VkWriteDescriptorSet`] structs.
    #[cfg(feature = "VK_KHR_push_descriptor")]
    #[inline(always)]
    pub unsafe fn push_descriptor_set_raw_khr(
        mut self,
        fn_provider: &(impl DevicePushDescriptorExtension + ?Sized),
        bind_point: PipelineBindPoint,
        pipeline_layout: &(impl VkHandle<Handle = brvk::VkPipelineLayout> + ?Sized),
        set: u32,
        writes: &[brvk::VkWriteDescriptorSet],
    ) -> Self {
        unsafe {
            (fn_provider.cmd_push_descriptor_set_khr_fn().0)(
                self.ptr.native_ptr_mut(),
                bind_point as _,
                pipeline_layout.native_ptr(),
                set,
                writes.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(writes),
            );
        }

        self
    }

    /// Push descriptor updates into a command buffer
    ///
    /// # Safety
    ///
    /// passed `writes` must have valid [`VkWriteDescriptorSet`] structs.
    #[cfg(feature = "Allow1_4APIs")]
    #[inline(always)]
    pub unsafe fn push_descriptor_set_raw(
        mut self,
        bind_point: PipelineBindPoint,
        pipeline_layout: &(impl VkHandle<Handle = brvk::VkPipelineLayout> + ?Sized),
        set: u32,
        writes: &[brvk::VkWriteDescriptorSet],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_push_descriptor_set(
                self.ptr.native_ptr_mut(),
                bind_point as _,
                pipeline_layout.native_ptr(),
                set,
                writes.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(writes),
            );
        }

        self
    }

    /// Push descriptor updates into a command buffer
    #[cfg(feature = "VK_KHR_push_descriptor")]
    #[cfg(feature = "alloc")]
    #[inline(always)]
    pub fn push_descriptor_set_alloc_khr(
        self,
        fn_provider: &(impl DevicePushDescriptorExtension + ?Sized),
        bind_point: PipelineBindPoint,
        pipeline_layout: &(impl VkHandle<Handle = brvk::VkPipelineLayout> + ?Sized),
        set: u32,
        writes: &[crate::DescriptorSetWriteInfo],
    ) -> Self {
        unsafe {
            self.push_descriptor_set_raw_khr(
                fn_provider,
                bind_point,
                pipeline_layout,
                set,
                &crate::alloc::collect_vec(writes.iter().map(|x| x.make_structure())),
            )
        }
    }

    /// Push descriptor updates into a command buffer
    #[cfg(feature = "Allow1_4APIs")]
    #[cfg(feature = "alloc")]
    #[inline]
    pub fn push_descriptor_set_alloc(
        self,
        bind_point: PipelineBindPoint,
        pipeline_layout: &(impl VkHandle<Handle = brvk::VkPipelineLayout> + ?Sized),
        set: u32,
        writes: &[crate::DescriptorSetWriteInfo],
    ) -> Self {
        unsafe {
            self.push_descriptor_set_raw(
                bind_point,
                pipeline_layout,
                set,
                &crate::alloc::collect_vec(writes.iter().map(|x| x.make_structure())),
            )
        }
    }
}

/// Graphics Commands: Updating dynamic states
#[implements]
impl<'d> CmdRecord<'d> {
    /// Set the viewport on a command buffer
    #[inline(always)]
    pub fn set_viewport(mut self, first: u32, viewports: &[brvk::VkViewport]) -> Self {
        unsafe {
            brvk::fns::cmd_set_viewport(
                self.ptr.native_ptr_mut(),
                first,
                viewports.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(viewports),
            );
        }
        self
    }

    /// Set the dynamic scissor rectangles on a command buffer
    #[inline(always)]
    pub fn set_scissor(mut self, first: u32, scissors: &[brvk::VkRect2D]) -> Self {
        unsafe {
            brvk::fns::cmd_set_scissor(
                self.ptr.native_ptr_mut(),
                first,
                scissors.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(scissors),
            );
        }
        self
    }

    /// Set the dynamic line width state
    #[inline(always)]
    pub fn set_line_width(mut self, w: f32) -> Self {
        unsafe {
            brvk::fns::cmd_set_line_width(self.ptr.native_ptr_mut(), w);
        }
        self
    }

    /// Set the depth bias dynamic state
    #[inline(always)]
    pub fn set_depth_bias(mut self, constant_factor: f32, clamp: f32, slope_factor: f32) -> Self {
        unsafe {
            brvk::fns::cmd_set_depth_bias(self.ptr.native_ptr_mut(), constant_factor, clamp, slope_factor);
        }
        self
    }

    /// Set the values of blend constants
    #[inline(always)]
    pub fn set_blend_constants(mut self, blend_constants: &[f32; 4]) -> Self {
        unsafe {
            brvk::fns::cmd_set_blend_constants(self.ptr.native_ptr_mut(), blend_constants.as_ptr());
        }
        self
    }

    /// Set the depth bounds test values for a command buffer
    #[inline(always)]
    pub fn set_depth_bounds(mut self, bounds: core::ops::Range<f32>) -> Self {
        unsafe {
            brvk::fns::cmd_set_depth_bounds(self.ptr.native_ptr_mut(), bounds.start, bounds.end);
        }
        self
    }

    /// Set the stencil compare mask dynamic state
    #[inline(always)]
    pub fn set_stencil_compare_mask(mut self, face_mask: StencilFaceMask, compare_mask: u32) -> Self {
        unsafe {
            brvk::fns::cmd_set_stencil_compare_mask(self.ptr.native_ptr_mut(), face_mask as _, compare_mask);
        }
        self
    }

    /// Set the stencil write mask dynamic state
    #[inline(always)]
    pub fn set_stencil_write_mask(mut self, face_mask: StencilFaceMask, write_mask: u32) -> Self {
        unsafe {
            brvk::fns::cmd_set_stencil_write_mask(self.ptr.native_ptr_mut(), face_mask as _, write_mask);
        }
        self
    }

    /// Set the stencil reference dynamic state
    #[inline(always)]
    pub fn set_stencil_reference(mut self, face_mask: StencilFaceMask, reference: u32) -> Self {
        unsafe {
            brvk::fns::cmd_set_stencil_reference(self.ptr.native_ptr_mut(), face_mask as _, reference);
        }
        self
    }

    /// Set the sample locations state
    #[cfg(feature = "VK_EXT_sample_locations")]
    #[inline]
    pub fn set_sample_locations(
        mut self,
        fn_provider: &(impl DeviceSampleLocationsExtension + ?Sized),
        info: &brvk::VkSampleLocationsInfoEXT,
    ) -> Self {
        unsafe {
            (fn_provider.cmd_set_sample_locations_ext_fn().0)(self.ptr.native_ptr_mut(), info);
        }

        self
    }
}

/// Graphics Commands: Binding Buffers
#[implements]
impl<'d> CmdRecord<'d> {
    /// Bind an index buffer to a command buffer
    #[inline(always)]
    pub fn bind_index_buffer(
        mut self,
        buffer: &(impl VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        offset: usize,
        index_type: IndexType,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_bind_index_buffer(
                self.ptr.native_ptr_mut(),
                buffer.native_ptr(),
                offset as _,
                index_type as _,
            );
        }
        self
    }

    /// Bind vertex buffers to a command buffer
    #[inline(always)]
    pub fn bind_vertex_buffers(
        mut self,
        first: u32,
        buffers: &[VkHandleRef<brvk::VkBuffer>],
        offsets: &[brvk::VkDeviceSize],
    ) -> Self {
        assert_eq!(buffers.len(), offsets.len());

        unsafe {
            brvk::fns::cmd_bind_vertex_buffers(
                self.ptr.native_ptr_mut(),
                first,
                buffers.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(buffers).cast(),
                crate::ffi_helper::slice_as_ptr_empty_null(offsets),
            );
        }
        self
    }

    /// Bind vertex buffers to a command buffer
    #[inline(always)]
    pub fn bind_vertex_buffer_array<const N: usize>(
        mut self,
        first: u32,
        buffers: &[VkHandleRef<brvk::VkBuffer>; N],
        offsets: &[brvk::VkDeviceSize; N],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_bind_vertex_buffers(
                self.ptr.native_ptr_mut(),
                first,
                N as _,
                crate::ffi_helper::slice_as_ptr_empty_null(buffers).cast(),
                crate::ffi_helper::slice_as_ptr_empty_null(offsets),
            );
        }
        self
    }
}

/// Graphics Commands: Inside a Render Pass
#[implements]
impl<'d> CmdRecord<'d> {
    /// Draw primitives
    #[inline(always)]
    pub fn draw(mut self, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> Self {
        unsafe {
            brvk::fns::cmd_draw(
                self.ptr.native_ptr_mut(),
                vertex_count,
                instance_count,
                first_vertex,
                first_instance,
            );
        }
        self
    }

    /// Issue an indexed draw into a command buffer
    #[inline(always)]
    pub fn draw_indexed(
        mut self,
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_draw_indexed(
                self.ptr.native_ptr_mut(),
                index_count,
                instance_count,
                first_index,
                vertex_offset,
                first_instance,
            );
        }
        self
    }

    /// Issue an indirect draw into a command buffer
    #[inline(always)]
    pub fn draw_indirect(
        mut self,
        buffer: &(impl VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        offset: brvk::VkDeviceSize,
        draw_count: u32,
        stride: u32,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_draw_indirect(
                self.ptr.native_ptr_mut(),
                buffer.native_ptr(),
                offset,
                draw_count,
                stride,
            );
        }
        self
    }

    /// Perform an indexed indirect draw
    #[inline(always)]
    pub fn draw_indexed_indirect(
        mut self,
        buffer: &(impl VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        offset: brvk::VkDeviceSize,
        draw_count: u32,
        stride: u32,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_draw_indexed_indirect(
                self.ptr.native_ptr_mut(),
                buffer.native_ptr(),
                offset,
                draw_count,
                stride,
            );
        }
        self
    }
}

/// Compute Commands: Dispatching kernels
#[implements]
impl<'d> CmdRecord<'d> {
    /// Dispatch compute work items
    #[inline(always)]
    pub fn dispatch(mut self, group_count_x: u32, group_count_y: u32, group_count_z: u32) -> Self {
        unsafe {
            brvk::fns::cmd_dispatch(self.ptr.native_ptr_mut(), group_count_x, group_count_y, group_count_z);
        }
        self
    }

    /// Dispatch compute work items using indirect parameters
    #[inline(always)]
    pub fn dispatch_indirect(
        mut self,
        buffer: &(impl crate::VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        offset: brvk::VkDeviceSize,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_dispatch_indirect(self.ptr.native_ptr_mut(), buffer.native_ptr(), offset);
        }
        self
    }
}

/// Transfer Commands: Copying resources
#[implements]
impl<'d> CmdRecord<'d> {
    /// Copy data between buffer regions
    #[inline(always)]
    pub fn copy_buffer(
        mut self,
        src: &(impl crate::VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        dst: &(impl crate::VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        regions: &[BufferCopy],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_copy_buffer(
                self.ptr.native_ptr_mut(),
                src.native_ptr(),
                dst.native_ptr(),
                regions.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(regions).cast(),
            );
        }
        self
    }

    /// Copy data between images
    #[inline(always)]
    pub fn copy_image(
        mut self,
        src: &(impl crate::VkHandle<Handle = brvk::VkImage> + ?Sized),
        src_layout: ImageLayout,
        dst: &(impl crate::VkHandle<Handle = brvk::VkImage> + ?Sized),
        dst_layout: ImageLayout,
        regions: &[ImageCopy],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_copy_image(
                self.ptr.native_ptr_mut(),
                src.native_ptr(),
                src_layout as _,
                dst.native_ptr(),
                dst_layout as _,
                regions.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(regions).cast(),
            );
        }
        self
    }

    /// Copy regions of an image, potentially performing format conversion
    #[inline(always)]
    pub fn blit_image(
        mut self,
        src: &(impl crate::VkHandle<Handle = brvk::VkImage> + ?Sized),
        src_layout: ImageLayout,
        dst: &(impl crate::VkHandle<Handle = brvk::VkImage> + ?Sized),
        dst_layout: ImageLayout,
        regions: &[brvk::VkImageBlit],
        filter: FilterMode,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_blit_image(
                self.ptr.native_ptr_mut(),
                src.native_ptr(),
                src_layout as _,
                dst.native_ptr(),
                dst_layout as _,
                regions.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(regions),
                filter as _,
            );
        }
        self
    }

    /// Copy data from a buffer into an image
    #[inline(always)]
    pub fn copy_buffer_to_image(
        mut self,
        src_buffer: &(impl crate::VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        dst_image: &(impl crate::VkHandle<Handle = brvk::VkImage> + ?Sized),
        dst_layout: ImageLayout,
        regions: &[brvk::VkBufferImageCopy],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_copy_buffer_to_image(
                self.ptr.native_ptr_mut(),
                src_buffer.native_ptr(),
                dst_image.native_ptr(),
                dst_layout as _,
                regions.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(regions),
            );
        }
        self
    }

    /// Copy image data into a buffer
    #[inline(always)]
    pub fn copy_image_to_buffer(
        mut self,
        src_image: &(impl crate::VkHandle<Handle = brvk::VkImage> + ?Sized),
        src_layout: ImageLayout,
        dst_buffer: &(impl crate::VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        regions: &[brvk::VkBufferImageCopy],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_copy_image_to_buffer(
                self.ptr.native_ptr_mut(),
                src_image.native_ptr(),
                src_layout as _,
                dst_buffer.native_ptr(),
                regions.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(regions),
            );
        }
        self
    }

    /// Update a buffer's contents from host memory
    /// # Safety
    /// This wrapper does not provide any checks(simply calls underlying api)
    #[inline(always)]
    pub unsafe fn update_buffer_raw(
        mut self,
        dst: &(impl crate::VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        dst_offset: brvk::VkDeviceSize,
        size: brvk::VkDeviceSize,
        data: *const core::ffi::c_void,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_update_buffer(self.ptr.native_ptr_mut(), dst.native_ptr(), dst_offset, size, data);
        }
        self
    }

    /// Update a buffer's contents from host memory
    #[inline(always)]
    pub fn update_buffer<T>(
        self,
        dst: &(impl crate::VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        dst_offset: brvk::VkDeviceSize,
        size: brvk::VkDeviceSize,
        data: &T,
    ) -> Self {
        assert!(
            size <= size_of::<T>() as brvk::VkDeviceSize,
            "Updated size exceeds size of datatype"
        );

        unsafe { self.update_buffer_raw(dst, dst_offset, size, data as *const _ as _) }
    }

    /// Update a buffer's contents from host memory(updated entire memory that is length of data size)
    #[inline(always)]
    pub fn update_buffer_exact<T>(
        self,
        dst: &(impl crate::VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        dst_offset: brvk::VkDeviceSize,
        data: &T,
    ) -> Self {
        unsafe {
            self.update_buffer_raw(
                dst,
                dst_offset,
                size_of_val(data) as _,
                core::ptr::from_ref(data).cast(),
            )
        }
    }

    /// Update a buffer's contents from a slice of host memory
    #[inline(always)]
    pub fn update_buffer_slice<T>(
        self,
        dst: &(impl crate::VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        dst_offset: brvk::VkDeviceSize,
        data: &[T],
    ) -> Self {
        unsafe { self.update_buffer_raw(dst, dst_offset, size_of_val(data) as _, data.as_ptr().cast()) }
    }
}

/// Graphics/Compute Commands: Transfer-like(clearing/filling) commands
#[implements]
impl<'d> CmdRecord<'d> {
    /// Fill a region of a buffer with a fixed value
    #[inline(always)]
    pub fn fill_buffer(
        mut self,
        dst: &(impl crate::VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        byte_range: core::ops::Range<DeviceSize>,
        data: u32,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_fill_buffer(
                self.ptr.native_ptr_mut(),
                dst.native_ptr(),
                byte_range.start,
                byte_range.end - byte_range.start,
                data,
            );
        }
        self
    }

    /// Clear regions of a color image
    #[inline(always)]
    pub fn clear_color_image(
        mut self,
        image: &(impl crate::VkHandle<Handle = brvk::VkImage> + ?Sized),
        layout: ImageLayout,
        colors: &[ClearColorValue],
        ranges: &[ImageSubresourceRange],
    ) -> Self {
        assert_eq!(colors.len(), ranges.len());

        unsafe {
            brvk::fns::cmd_clear_color_image(
                self.ptr.native_ptr_mut(),
                image.native_ptr(),
                layout as _,
                crate::ffi_helper::slice_as_ptr_empty_null(colors).cast(),
                ranges.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(ranges).cast(),
            );
        }
        self
    }

    /// Fill regions of a combined depth/stencil image
    #[inline(always)]
    pub fn clear_depth_stencil_image(
        mut self,
        image: &(impl crate::VkHandle<Handle = brvk::VkImage> + ?Sized),
        layout: ImageLayout,
        depth: f32,
        stencil: u32,
        ranges: &[ImageSubresourceRange],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_clear_depth_stencil_image(
                self.ptr.native_ptr_mut(),
                image.native_ptr(),
                layout as _,
                &brvk::VkClearDepthStencilValue { depth, stencil },
                ranges.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(ranges).cast(),
            );
        }
        self
    }

    /// Clear regions within currently bound framebuffer attachments
    #[inline(always)]
    pub fn clear_attachments(mut self, attachments: &[brvk::VkClearAttachment], rects: &[brvk::VkClearRect]) -> Self {
        unsafe {
            brvk::fns::cmd_clear_attachments(
                self.ptr.native_ptr_mut(),
                attachments.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(attachments),
                rects.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(rects),
            );
        }
        self
    }
}

/// Graphics Commands: Executing Subcommands
#[implements]
impl<'d> CmdRecord<'d> {
    /// Execute a secondary command buffer from a primary command buffer
    /// # Safety
    ///
    /// Caller must be primary buffer and in the render pass when executing secondary command buffer
    #[inline(always)]
    pub unsafe fn execute_commands(mut self, buffers: &[VkHandleRef<brvk::VkCommandBuffer>]) -> Self {
        unsafe {
            brvk::fns::cmd_execute_commands(
                self.ptr.native_ptr_mut(),
                buffers.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(buffers).cast(),
            );
        }
        self
    }
}

/// Graphics Commands: Resolving an image to another image
#[implements]
impl<'d> CmdRecord<'d> {
    /// Resolve regions of an image
    #[inline(always)]
    pub fn resolve_image(
        mut self,
        src: &(impl crate::VkHandle<Handle = brvk::VkImage> + ?Sized),
        src_layout: ImageLayout,
        dst: &(impl crate::VkHandle<Handle = brvk::VkImage> + ?Sized),
        dst_layout: ImageLayout,
        regions: &[brvk::VkImageResolve],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_resolve_image(
                self.ptr.native_ptr_mut(),
                src.native_ptr(),
                src_layout as _,
                dst.native_ptr(),
                dst_layout as _,
                regions.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(regions),
            )
        };
        self
    }
}

/// Graphics/Compute Commands: Synchronization between command buffers/queues
#[implements]
impl<'d> CmdRecord<'d> {
    /// Set an event object to signaled state
    #[inline(always)]
    pub fn set_event(
        mut self,
        event: &(impl VkHandle<Handle = brvk::VkEvent> + ?Sized),
        stage_mask: PipelineStageFlags,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_set_event(self.ptr.native_ptr_mut(), event.native_ptr(), stage_mask.0);
        }
        self
    }

    /// Reset an event object to non-signaled state
    #[inline(always)]
    pub fn reset_event(
        mut self,
        event: &(impl VkHandle<Handle = brvk::VkEvent> + ?Sized),
        stage_mask: PipelineStageFlags,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_reset_event(self.ptr.native_ptr_mut(), event.native_ptr(), stage_mask.0);
        }
        self
    }

    /// Wait for one or more events and insert a set of memory
    #[inline(always)]
    pub fn wait_events(
        mut self,
        events: &[VkHandleRef<brvk::VkEvent>],
        src_stage_mask: PipelineStageFlags,
        dst_stage_mask: PipelineStageFlags,
        memory_barriers: &[brvk::VkMemoryBarrier],
        buffer_memory_barriers: &[BufferMemoryBarrier],
        image_memory_barriers: &[ImageMemoryBarrier],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_wait_events(
                self.ptr.native_ptr_mut(),
                events.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(events) as _,
                src_stage_mask.0,
                dst_stage_mask.0,
                memory_barriers.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(memory_barriers),
                buffer_memory_barriers.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(buffer_memory_barriers) as _,
                image_memory_barriers.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(image_memory_barriers) as _,
            );
        }
        self
    }

    /// Insert a memory dependency
    #[inline(always)]
    pub fn pipeline_barrier(
        mut self,
        src_stage_mask: PipelineStageFlags,
        dst_stage_mask: PipelineStageFlags,
        dependency_flags: brvk::VkDependencyFlags,
        memory_barriers: &[MemoryBarrier],
        buffer_memory_barriers: &[BufferMemoryBarrier],
        image_memory_barriers: &[ImageMemoryBarrier],
    ) -> Self {
        unsafe {
            brvk::fns::cmd_pipeline_barrier(
                self.ptr.native_ptr_mut(),
                src_stage_mask.0,
                dst_stage_mask.0,
                dependency_flags,
                memory_barriers.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(memory_barriers).cast(),
                buffer_memory_barriers.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(buffer_memory_barriers).cast(),
                image_memory_barriers.len() as _,
                crate::ffi_helper::slice_as_ptr_empty_null(image_memory_barriers).cast(),
            );
        }
        self
    }

    /// Insert a memory dependency
    #[cfg(feature = "VK_KHR_synchronization2")]
    #[inline(always)]
    pub fn pipeline_barrier_2_khr(
        mut self,
        fn_provider: &(impl DeviceSynchronization2Extension + ?Sized),
        dependency_info: &crate::DependencyInfo,
    ) -> Self {
        unsafe {
            (fn_provider.cmd_pipeline_barrier_2_khr_fn().0)(self.ptr.native_ptr_mut(), dependency_info as *const _ as _)
        }

        self
    }

    /// Insert a memory dependency
    #[cfg(feature = "Allow1_3APIs")]
    #[inline(always)]
    pub fn pipeline_barrier_2(mut self, dependency_info: &crate::DependencyInfo) -> Self {
        unsafe { brvk::fns::cmd_pipeline_barrier2(self.ptr.native_ptr_mut(), dependency_info as *const _ as _) }

        self
    }
}

/// Graphics/Compute Commands: Querying
#[implements]
impl<'d> CmdRecord<'d> {
    /// Begin a query
    #[inline(always)]
    pub fn begin_query(
        mut self,
        pool: &(impl VkHandle<Handle = brvk::VkQueryPool> + ?Sized),
        query: u32,
        flags: brvk::VkQueryControlFlags,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_begin_query(self.ptr.native_ptr_mut(), pool.native_ptr(), query, flags);
        }
        self
    }

    /// Ends a query
    #[inline(always)]
    pub fn end_query(mut self, pool: &(impl VkHandle<Handle = brvk::VkQueryPool> + ?Sized), query: u32) -> Self {
        unsafe {
            brvk::fns::cmd_end_query(self.ptr.native_ptr_mut(), pool.native_ptr(), query);
        }
        self
    }

    /// Reset queries in a query pool
    #[inline(always)]
    pub fn reset_query_pool(
        mut self,
        pool: &(impl VkHandle<Handle = brvk::VkQueryPool> + ?Sized),
        range: core::ops::Range<u32>,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_reset_query_pool(
                self.ptr.native_ptr_mut(),
                pool.native_ptr(),
                range.start,
                range.end - range.start,
            );
        }
        self
    }

    /// Write a device timestamp into a query object
    #[inline(always)]
    pub fn write_timestamp(
        mut self,
        stage: PipelineStageFlags,
        pool: &(impl VkHandle<Handle = brvk::VkQueryPool> + ?Sized),
        query: u32,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_write_timestamp(self.ptr.native_ptr_mut(), stage.0, pool.native_ptr(), query);
        }
        self
    }

    /// Copy the results of queries in a query pool to a buffer object
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn copy_query_pool_results(
        mut self,
        pool: &(impl VkHandle<Handle = brvk::VkQueryPool> + ?Sized),
        range: core::ops::Range<u32>,
        dst: &(impl VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        dst_offset: brvk::VkDeviceSize,
        stride: brvk::VkDeviceSize,
        flags: QueryResultFlags,
    ) -> Self {
        unsafe {
            brvk::fns::cmd_copy_query_pool_results(
                self.ptr.native_ptr_mut(),
                pool.native_ptr(),
                range.start,
                range.end - range.start,
                dst.native_ptr(),
                dst_offset,
                stride,
                flags.bits(),
            );
        }
        self
    }
}

/// Graphics/Compute Commands: Miscellaneous
#[implements]
impl<'d> CmdRecord<'d> {
    /// Inject imperative command generation in method-chaining
    #[inline(always)]
    pub fn inject(self, op: impl FnOnce(Self) -> Self) -> Self {
        op(self)
    }
}

/// A color value representation for clearing operations.
/// Constructable from RGBA values using `From::from`.
#[repr(transparent)]
pub struct ClearColorValue(pub brvk::VkClearColorValue);
impl From<[f32; 4]> for ClearColorValue {
    #[inline(always)]
    fn from(c: [f32; 4]) -> Self {
        Self(brvk::VkClearColorValue { float32: c })
    }
}
impl From<[i32; 4]> for ClearColorValue {
    #[inline(always)]
    fn from(c: [i32; 4]) -> Self {
        Self(brvk::VkClearColorValue { int32: c })
    }
}
impl From<[u32; 4]> for ClearColorValue {
    #[inline(always)]
    fn from(c: [u32; 4]) -> Self {
        Self(brvk::VkClearColorValue { uint32: c })
    }
}

#[repr(transparent)]
pub struct ClearValue(pub brvk::VkClearValue);
impl ClearValue {
    /// Constructs a `ClearValue` which represents clearing color value
    #[inline(always)]
    pub fn color(c: impl Into<ClearColorValue>) -> Self {
        Self(brvk::VkClearValue { color: c.into().0 })
    }

    /// Constructs a `ClearValue` which represents clearing color value
    pub const fn color_f32(c: [f32; 4]) -> Self {
        Self(brvk::VkClearValue {
            color: brvk::VkClearColorValue { float32: c },
        })
    }
    /// Constructs a `ClearValue` which represents clearing color value
    pub const fn color_u32(c: [u32; 4]) -> Self {
        Self(brvk::VkClearValue {
            color: brvk::VkClearColorValue { uint32: c },
        })
    }
    /// Constructs a `ClearValue` which represents clearing color value
    pub const fn color_i32(c: [i32; 4]) -> Self {
        Self(brvk::VkClearValue {
            color: brvk::VkClearColorValue { int32: c },
        })
    }
    /// Constructs a `ClearValue` which represents clearing both depth and stencil values
    pub const fn depth_stencil(depth: f32, stencil: u32) -> Self {
        Self(brvk::VkClearValue {
            depthStencil: brvk::VkClearDepthStencilValue { depth, stencil },
        })
    }
}

/// Type of index buffer indices
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexType {
    /// Indices are 8-bit unsigned integer values
    #[cfg(feature = "VK_KHR_index_type_uint8")]
    U8 = brvk::VK_INDEX_TYPE_UINT8_KHR,
    /// Indices are 16-bit unsigned integer values
    U16 = brvk::VK_INDEX_TYPE_UINT16,
    /// Indices are 32-bit unsigned integer values
    U32 = brvk::VK_INDEX_TYPE_UINT32,
}

/// Enabling or disabling the occlusion query
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcclusionQuery {
    Disable,
    Enable,
    /// `brvk::VK_QUERY_CONTROL_PRECISE_BIT`
    Precise,
}

/// Access Types
pub struct AccessFlags {
    pub read: brvk::VkAccessFlags,
    pub write: brvk::VkAccessFlags,
}
impl AccessFlags {
    /// Specifies read access to an indirect command structure read as part of an indirect drawing or dispatch command.
    pub const INDIRECT_COMMAND_READ: brvk::VkAccessFlags = brvk::VK_ACCESS_INDIRECT_COMMAND_READ_BIT;
    /// Specifies read access to an index buffer as part of an indexed drawing command, bound by `vkCmdBindIndexBuffer`.
    pub const INDEX_READ: brvk::VkAccessFlags = brvk::VK_ACCESS_INDEX_READ_BIT;
    /// Specifies read access to a vertex buffer as part of a drawing command, bound by `vkCmdBindVertexBuffers`.
    pub const VERTEX_ATTRIBUTE_READ: brvk::VkAccessFlags = brvk::VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT;
    /// Specifies read access to a [uniform buffer](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#descriptorsets-uniformbuffer).
    pub const UNIFORM_READ: brvk::VkAccessFlags = brvk::VK_ACCESS_UNIFORM_READ_BIT;
    /// Specifies read access to an [input attachment](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#renderpass) within a render pass during fragment shading.
    pub const INPUT_ATTACHMENT_READ: brvk::VkAccessFlags = brvk::VK_ACCESS_INPUT_ATTACHMENT_READ_BIT;
    /// Specifies read/write access to a [storage buffer](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#descriptorsets-storagebuffer),
    /// [uniform texel buffer](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#descriptorsets-uniformtexelbuffer)(read only),
    /// [storage texel buffer](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#descriptorsets-storagetexelbuffer),
    /// [samples image](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#descriptorsets-sampledimage)(read only),
    /// or [storage image](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#descriptorsets-storageimage).
    pub const SHADER: Self = AccessFlags {
        read: brvk::VK_ACCESS_SHADER_READ_BIT,
        write: brvk::VK_ACCESS_SHADER_WRITE_BIT,
    };
    /// - `read`: Specifies read access to a [color attachment](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#renderpass),
    ///   such as via [blending](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#framebuffer-blending),
    ///   [logic operations](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#framebuffer-logicop),
    ///   or via certain [subpass load operations](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#framebuffer-logicop).
    /// - `write`: specifies write access to a [color or resolve attachment](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#renderpass)
    ///   during a [render pass](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#renderpass)
    ///   or via certain [subpass load and store operations](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#renderpass-load-store-ops).
    pub const COLOR_ATTACHMENT: Self = AccessFlags {
        read: brvk::VK_ACCESS_COLOR_ATTACHMENT_READ_BIT,
        write: brvk::VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
    };
    /// - `read`: Specifies read access to a [depth/stencil attachment](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#renderpass),
    ///   via [depth or stencil operations](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#fragops-ds-state)
    ///   or via certain [subpass load operations](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#renderpass-load-store-ops).
    /// - `write`: Specifies write access to a [depth/stencil attachment](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#renderpass),
    ///   via [depth or stencil operations](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#fragops-ds-state)
    ///   or via certain [subpass load and store operations](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#renderpass-load-store-ops).
    pub const DEPTH_STENCIL_ATTACHMENT: Self = AccessFlags {
        read: brvk::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT,
        write: brvk::VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT,
    };
    /// Specifies read/write access to an image or buffer in a [clear](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#clears)(write only)
    /// or [copy](https://www.khronos.org/registry/vulkan/specs/1.0/html/vkspec.html#copies) operation.
    pub const TRANSFER: Self = AccessFlags {
        read: brvk::VK_ACCESS_TRANSFER_READ_BIT,
        write: brvk::VK_ACCESS_TRANSFER_WRITE_BIT,
    };
    /// Specifies read/write access by a host operation.
    /// Accesses of this type are not performed through a resource, but directly on memory.
    pub const HOST: Self = AccessFlags {
        read: brvk::VK_ACCESS_HOST_READ_BIT,
        write: brvk::VK_ACCESS_HOST_WRITE_BIT,
    };
    /// Specifies read/write access via non-specific entities.
    /// These entities include the Vulkan device and host, but *may* also include entities external to the Vulkan device
    /// or otherwise not part of the core Vulkan pipeline.
    ///
    /// - When the `write` mask included in a source access mask, all writes that are performed by entities known to the
    ///   Vulkan device are made available.
    /// - When included in a destination access mask, makes all available writes visible to all future read accesses on
    ///   entities known to the Vulkan device.
    pub const MEMORY: Self = AccessFlags {
        read: brvk::VK_ACCESS_MEMORY_READ_BIT,
        write: brvk::VK_ACCESS_MEMORY_WRITE_BIT,
    };
}

/// Wrapper object of `brvk::VkMemoryBarrier`, describes a global memory barrier.
#[derive(Clone)]
#[repr(transparent)]
pub struct MemoryBarrier(brvk::VkMemoryBarrier);
impl MemoryBarrier {
    /// Construct a new barrier descriptor
    #[inline(always)]
    pub const fn new(src_access_mask: brvk::VkAccessFlags, dst_access_mask: brvk::VkAccessFlags) -> Self {
        Self(brvk::VkMemoryBarrier {
            sType: brvk::VkMemoryBarrier::TYPE,
            pNext: core::ptr::null(),
            srcAccessMask: src_access_mask,
            dstAccessMask: dst_access_mask,
        })
    }
}

/// Wrapper object of `brvk::VkImageMemoryBarrier`, derscribes a memory barrier of an image.
#[derive(Clone)]
#[repr(transparent)]
pub struct ImageMemoryBarrier(brvk::VkImageMemoryBarrier);
impl ImageMemoryBarrier {
    /// Construct a new barrier descriptor from discrete pair of resource and subresource core::ops::Range
    pub fn new(
        res: &(impl VkHandle<Handle = brvk::VkImage> + ?Sized),
        subres: impl Into<brvk::VkImageSubresourceRange>,
        trans: LayoutTransition,
    ) -> Self {
        Self(brvk::VkImageMemoryBarrier {
            sType: brvk::VkImageMemoryBarrier::TYPE,
            pNext: core::ptr::null(),
            image: res.native_ptr(),
            subresourceRange: subres.into(),
            oldLayout: trans.from as _,
            newLayout: trans.to as _,
            srcAccessMask: trans.from.default_access_mask(),
            dstAccessMask: trans.to.default_access_mask(),
            srcQueueFamilyIndex: brvk::VK_QUEUE_FAMILY_IGNORED,
            dstQueueFamilyIndex: brvk::VK_QUEUE_FAMILY_IGNORED,
        })
    }

    /// Update the source access mask
    #[inline]
    pub fn src_access_mask(mut self, mask: brvk::VkAccessFlags) -> Self {
        self.0.srcAccessMask = mask;
        self
    }

    /// Update the destination access mask
    #[inline]
    pub fn dest_access_mask(mut self, mask: brvk::VkAccessFlags) -> Self {
        self.0.dstAccessMask = mask;
        self
    }

    /// Update the access mask transition
    #[inline]
    pub fn access_mask_transition(mut self, src: brvk::VkAccessFlags, dst: brvk::VkAccessFlags) -> Self {
        self.0.srcAccessMask = src;
        self.0.dstAccessMask = dst;
        self
    }

    /// Flip access masks and image layouts
    #[inline]
    pub fn flip(mut self) -> Self {
        core::mem::swap(&mut self.0.srcAccessMask, &mut self.0.dstAccessMask);
        core::mem::swap(&mut self.0.oldLayout, &mut self.0.newLayout);
        self
    }
}
impl From<brvk::VkImageMemoryBarrier> for ImageMemoryBarrier {
    #[inline]
    fn from(v: brvk::VkImageMemoryBarrier) -> Self {
        Self(v)
    }
}
impl From<ImageMemoryBarrier> for brvk::VkImageMemoryBarrier {
    #[inline]
    fn from(v: ImageMemoryBarrier) -> Self {
        v.0
    }
}

/// Wrapper object of `brvk::VkBufferMemoryBarrier`, describes a memory barrier of a buffer.
#[derive(Clone)]
#[repr(transparent)]
pub struct BufferMemoryBarrier(brvk::VkBufferMemoryBarrier);
impl BufferMemoryBarrier {
    /// Construct a new buffer descriptor
    pub fn new(
        buf: &(impl VkHandle<Handle = brvk::VkBuffer> + ?Sized),
        range: core::ops::Range<brvk::VkDeviceSize>,
        src_access_mask: brvk::VkAccessFlags,
        dst_access_mask: brvk::VkAccessFlags,
    ) -> Self {
        Self(brvk::VkBufferMemoryBarrier {
            sType: brvk::VkBufferMemoryBarrier::TYPE,
            pNext: core::ptr::null(),
            buffer: buf.native_ptr(),
            offset: range.start,
            size: range.end - range.start,
            srcAccessMask: src_access_mask,
            dstAccessMask: dst_access_mask,
            srcQueueFamilyIndex: brvk::VK_QUEUE_FAMILY_IGNORED,
            dstQueueFamilyIndex: brvk::VK_QUEUE_FAMILY_IGNORED,
        })
    }

    /// Update the source access mask
    #[inline]
    pub fn src_access_mask(mut self, mask: brvk::VkAccessFlags) -> Self {
        self.0.srcAccessMask = mask;
        self
    }

    /// Update the destination access mask
    #[inline]
    pub fn dest_access_mask(mut self, mask: brvk::VkAccessFlags) -> Self {
        self.0.dstAccessMask = mask;
        self
    }

    /// Update the access mask transition
    #[inline]
    pub fn access_mask_transition(self, src: brvk::VkAccessFlags, dst: brvk::VkAccessFlags) -> Self {
        self.src_access_mask(src).dest_access_mask(dst)
    }

    /// Flip access masks
    #[inline]
    pub fn flip(mut self) -> Self {
        core::mem::swap(&mut self.0.srcAccessMask, &mut self.0.dstAccessMask);
        self
    }
}
impl From<brvk::VkBufferMemoryBarrier> for BufferMemoryBarrier {
    #[inline]
    fn from(v: brvk::VkBufferMemoryBarrier) -> Self {
        BufferMemoryBarrier(v)
    }
}
impl From<BufferMemoryBarrier> for brvk::VkBufferMemoryBarrier {
    #[inline]
    fn from(v: BufferMemoryBarrier) -> Self {
        v.0
    }
}

#[repr(transparent)]
pub struct BufferCopy(pub brvk::VkBufferCopy);
impl BufferCopy {
    pub const fn mirror(offset: brvk::VkDeviceSize, size: brvk::VkDeviceSize) -> Self {
        Self(brvk::VkBufferCopy {
            srcOffset: offset,
            dstOffset: offset,
            size,
        })
    }

    pub const fn mirror_data<T>(offset: brvk::VkDeviceSize) -> Self {
        Self::mirror(offset, core::mem::size_of::<T>() as _)
    }

    pub const fn copy_data<T>(src_offset: brvk::VkDeviceSize, dst_offset: brvk::VkDeviceSize) -> Self {
        Self(brvk::VkBufferCopy {
            srcOffset: src_offset,
            dstOffset: dst_offset,
            size: core::mem::size_of::<T>() as _,
        })
    }
}

#[repr(transparent)]
pub struct ImageCopy(pub brvk::VkImageCopy);
