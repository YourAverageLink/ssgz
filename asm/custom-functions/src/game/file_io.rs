use core::{
    alloc::Layout,
    cell::UnsafeCell,
    ffi::{c_char, c_void},
    ptr::NonNull,
};

use alloc::alloc::{alloc, dealloc, handle_alloc_error};

extern "C" {
    // fn requestFileLoadFromDiskOrDie(
    // path: *const c_char,
    // mount_direction: i32,
    // heap: *mut Heap,
    // ) -> *mut DVD_ToMainRam_Normal;
    // fn requestFileLoadFromDisk(
    // path: *const c_char,
    // mount_direction: i32,
    // heap: *mut Heap,
    // ) -> *mut DVD_ToMainRam_Normal;
    // fn Loader__request(
    // loader: *mut Loader,
    // path: *const c_char,
    // mount_direction: i32,
    // heap: *mut Heap,
    // ) -> *mut c_void;
    // fn __ct__Loader(loader: *mut Loader);
    // fn DVD_Command__waitUntilDone(_: *mut DVD_Command);
    // fn loadToMainRAM(
    // path: *const c_char,
    // dest: *mut u8,
    // heap: *mut Heap,
    // alloc_dir: EAllocDirection,
    // offset: u32,
    // p_read: *mut u32,
    // p_file_size: *mut u32,
    // );
    // fn IsExistPath(path: *const c_char) -> bool;
    fn DVDOpen(path: *const c_char, info: *mut c_void) -> bool;
    fn DVDClose(info: *mut c_void);
    fn DVDReadPrio(info: *mut c_void, dest: *mut c_void, size: i32, offset: i32, prio: i32) -> i32;
    // fn allocOnCurrentHeap(count: usize) -> *mut c_void;
}

fn alloc_aligned(layout: Layout) -> *mut u8 {
    if layout.size() == 0 {
        return NonNull::<u8>::dangling().as_ptr();
    }

    let ptr = unsafe { alloc(layout) };
    if ptr.is_null() {
        handle_alloc_error(layout);
    }
    ptr
}

struct AlignedIter<T> {
    ptr:    *mut T,
    layout: Option<Layout>,
    index:  usize,
    len:    usize,
}

impl<T> Iterator for AlignedIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index == self.len {
            return None;
        }

        let value = unsafe { self.ptr.add(self.index).read() };
        self.index += 1;
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.len - self.index;
        (remaining, Some(remaining))
    }
}

impl<T> Drop for AlignedIter<T> {
    fn drop(&mut self) {
        if let Some(layout) = self.layout {
            unsafe {
                dealloc(self.ptr as *mut u8, layout);
            }
        }
    }
}

#[repr(C)]
pub struct DVDFileHandle {
    info: UnsafeCell<[u8; 60usize]>,
}

impl Drop for DVDFileHandle {
    fn drop(&mut self) {
        unsafe {
            DVDClose(self.info.get() as *mut c_void);
        }
    }
}

impl DVDFileHandle {
    pub fn open(path: &str) -> Option<Self> {
        let mut info = [0u8; 60];
        if unsafe { DVDOpen(path.as_ptr() as *const i8, info.as_mut_ptr() as *mut c_void) } {
            Some(Self {
                info: UnsafeCell::new(info),
            })
        } else {
            None
        }
    }

    pub fn read_bytes(&self, dest: *mut c_void, size: i32, offset: i32) -> i32 {
        unsafe { DVDReadPrio(self.info.get() as *mut c_void, dest, size, offset, 2) }
    }

    pub fn read<T: Sized>(&self, offset: i32) -> T {
        let layout = Layout::new::<T>();
        let layout =
            Layout::from_size_align(layout.size(), core::cmp::max(32, layout.align())).unwrap();
        let ptr = alloc_aligned(layout) as *mut T;

        self.read_bytes(ptr as *mut c_void, core::mem::size_of::<T>() as i32, offset);
        let obj = unsafe { ptr.read() };
        if layout.size() != 0 {
            unsafe {
                dealloc(ptr as *mut u8, layout);
            }
        }
        obj
    }

    pub fn read_into_ptr<T: Sized>(&self, in_obj: *mut T, offset: i32) -> i32 {
        self.read_bytes(
            in_obj as *mut c_void,
            core::mem::size_of::<T>() as i32,
            offset,
        )
    }

    pub fn read_n_into_ptr<T: Sized>(&self, in_buf: *mut T, count: usize, offset: i32) -> i32 {
        self.read_bytes(
            in_buf as *mut c_void,
            (core::mem::size_of::<T>() * count) as i32,
            offset,
        )
    }

    pub fn read_from_array<T: Sized>(&self, in_obj: *mut T, index: i32, offset: i32) -> i32 {
        let size = core::mem::size_of::<T>() as i32;
        self.read_bytes(in_obj as *mut c_void, size, offset + size * index)
    }

    pub fn read_iter<T: Sized>(&self, offset: i32, count: usize) -> impl Iterator<Item = T> {
        let layout = Layout::array::<T>(count).unwrap();
        let layout =
            Layout::from_size_align(layout.size(), core::cmp::max(32, layout.align())).unwrap();
        let ptr = alloc_aligned(layout) as *mut T;
        let values = AlignedIter {
            ptr,
            layout: if layout.size() == 0 {
                None
            } else {
                Some(layout)
            },
            index: 0,
            len: count,
        };

        self.read_n_into_ptr(values.ptr, count, offset);
        values
    }
}
