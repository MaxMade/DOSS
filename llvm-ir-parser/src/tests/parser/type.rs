#![cfg(test)]

extern crate std;

use std::vec;

use core::mem::align_of;
use core::mem::size_of;

use crate::internal_bitcode::blocks::r#type as ty;
use crate::tests::common;

#[test]
#[should_panic]
fn size_numentry() {
    common::init();
    let ty = ty::Type::Numentry { len: 0 };
    ty.size();
}

#[test]
#[should_panic]
fn alignment_numentry() {
    common::init();
    let ty = ty::Type::Numentry { len: 0 };
    ty.alignment();
}

#[test]
fn offset_of_numentry() {
    common::init();
    let ty = ty::Type::Numentry { len: 0 };
    assert_eq!(ty.offset_of(0), None);
}

#[test]
#[should_panic]
fn size_void() {
    common::init();
    let ty = ty::Type::Void;
    ty.size();
}

#[test]
#[should_panic]
fn alignment_void() {
    common::init();
    let ty = ty::Type::Void;
    ty.alignment();
}

#[test]
fn offset_of_void() {
    common::init();
    let ty = ty::Type::Void;
    assert_eq!(ty.offset_of(0), None);
}

#[test]
fn size_float() {
    common::init();
    let ty = ty::Type::Float;
    assert_eq!(ty.size(), size_of::<f32>());
}

#[test]
fn alignment_float() {
    common::init();
    let ty = ty::Type::Float;
    assert_eq!(ty.alignment(), align_of::<f32>());
}

#[test]
fn offset_of_float() {
    common::init();
    let ty = ty::Type::Float;
    assert_eq!(ty.offset_of(0), None);
}

#[test]
fn size_double() {
    common::init();
    let ty = ty::Type::Double;
    assert_eq!(ty.size(), size_of::<f64>());
}

#[test]
fn alignment_double() {
    common::init();
    let ty = ty::Type::Double;
    assert_eq!(ty.alignment(), align_of::<f64>());
}

#[test]
fn offset_of_double() {
    common::init();
    let ty = ty::Type::Double;
    assert_eq!(ty.offset_of(0), None);
}

#[test]
#[should_panic]
fn size_label() {
    common::init();
    let ty = ty::Type::Label;
    ty.size();
}

#[test]
#[should_panic]
fn alignment_label() {
    common::init();
    let ty = ty::Type::Label;
    ty.alignment();
}

#[test]
fn offset_of_label() {
    common::init();
    let ty = ty::Type::Label;
    assert_eq!(ty.offset_of(0), None);
}

#[test]
fn size_1bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 1 };
    assert_eq!(ty.size(), size_of::<bool>());
}

#[test]
fn alignment_1bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 1 };
    assert_eq!(ty.size(), align_of::<bool>());
}

#[test]
fn offset_of_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 8 };
    assert_eq!(ty.offset_of(0), None);
}

#[test]
#[should_panic]
fn size_2bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 2 };
    ty.size();
}

#[test]
#[should_panic]
fn alignment_2bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 2 };
    ty.alignment();
}

#[test]
fn size_8bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 8 };
    assert_eq!(ty.size(), size_of::<i8>());
}

#[test]
fn alignment_8bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 8 };
    assert_eq!(ty.size(), align_of::<i8>());
}

#[test]
fn size_16bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 16 };
    assert_eq!(ty.size(), size_of::<i16>());
}

#[test]
fn alignment_16bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 16 };
    assert_eq!(ty.size(), align_of::<i16>());
}

#[test]
fn size_32bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 32 };
    assert_eq!(ty.size(), size_of::<i32>());
}

#[test]
fn alignment_32bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 32 };
    assert_eq!(ty.size(), align_of::<i32>());
}

#[test]
fn size_64bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 64 };
    assert_eq!(ty.size(), size_of::<i64>());
}

#[test]
fn alignment_64bit_integer() {
    common::init();
    let ty = ty::Type::Integer { width: 64 };
    assert_eq!(ty.size(), align_of::<i64>());
}

#[test]
fn size_pointer() {
    common::init();
    let pointee_ty = ty::Type::Integer { width: 64 };
    let pointee_ty = ty::TypeInternalRef::new(pointee_ty);
    let ty = ty::Type::Pointer {
        ty: pointee_ty,
        addr_space: 0,
    };
    assert_eq!(ty.size(), size_of::<*const u64>());
}

#[test]
fn alignment_pointer() {
    common::init();
    let pointee_ty = ty::Type::Integer { width: 64 };
    let pointee_ty = ty::TypeInternalRef::new(pointee_ty);
    let ty = ty::Type::Pointer {
        ty: pointee_ty,
        addr_space: 0,
    };
    assert_eq!(ty.alignment(), align_of::<*const u64>());
}

#[test]
fn offset_of_pointer() {
    common::init();
    let pointee_ty = ty::Type::Integer { width: 64 };
    let pointee_ty = ty::TypeInternalRef::new(pointee_ty);
    let ty = ty::Type::Pointer {
        ty: pointee_ty.clone(),
        addr_space: 0,
    };
    assert_eq!(ty.offset_of(2), Some(2 * pointee_ty.as_ref().size()));
}

#[test]
fn size_array() {
    common::init();
    let element_ty = ty::Type::Integer { width: 64 };
    let element_ty = ty::TypeInternalRef::new(element_ty);
    let len = 42;
    let ty = ty::Type::Array {
        len,
        ty: element_ty.clone(),
    };

    assert_eq!(ty.size(), len * element_ty.as_ref().size());
}

#[test]
fn alignment_array() {
    common::init();
    let element_ty = ty::Type::Integer { width: 64 };
    let element_ty = ty::TypeInternalRef::new(element_ty);
    let len = 42;
    let ty = ty::Type::Array {
        len,
        ty: element_ty.clone(),
    };

    assert_eq!(ty.alignment(), element_ty.as_ref().alignment());
}

#[test]
fn offset_of_array() {
    common::init();
    let element_ty = ty::Type::Integer { width: 64 };
    let element_ty = ty::TypeInternalRef::new(element_ty);
    let len = 42;
    let ty = ty::Type::Array {
        len,
        ty: element_ty.clone(),
    };

    assert_eq!(ty.offset_of(0), Some(0));
    assert_eq!(ty.offset_of(1), Some(1 * element_ty.as_ref().size()));
    assert_eq!(ty.offset_of(2), Some(2 * element_ty.as_ref().size()));
    assert_eq!(ty.offset_of(3), Some(3 * element_ty.as_ref().size()));
    assert_eq!(ty.offset_of(42), None);
}

#[test]
fn size_empty_array() {
    common::init();
    let element_ty = ty::Type::Integer { width: 64 };
    let element_ty = ty::TypeInternalRef::new(element_ty);
    let len = 0;
    let ty = ty::Type::Array {
        len,
        ty: element_ty.clone(),
    };

    assert_eq!(ty.size(), 0);
}

#[test]
fn alignment_empty_array() {
    common::init();
    let element_ty = ty::Type::Integer { width: 64 };
    let element_ty = ty::TypeInternalRef::new(element_ty);
    let len = 0;
    let ty = ty::Type::Array {
        len,
        ty: element_ty.clone(),
    };

    assert_eq!(ty.alignment(), element_ty.as_ref().alignment());
}

#[test]
fn offset_of_empty_array() {
    common::init();
    let element_ty = ty::Type::Integer { width: 64 };
    let element_ty = ty::TypeInternalRef::new(element_ty);
    let len = 0;
    let ty = ty::Type::Array {
        len,
        ty: element_ty.clone(),
    };

    assert_eq!(ty.offset_of(0), None);
}

#[test]
#[should_panic]
fn size_metadata() {
    common::init();
    let ty = ty::Type::Metadata;
    ty.size();
}

#[test]
#[should_panic]
fn alignment_metadata() {
    common::init();
    let ty = ty::Type::Metadata;
    ty.alignment();
}

#[test]
fn offset_of_metadata() {
    common::init();
    let ty = ty::Type::Metadata;
    assert_eq!(ty.offset_of(0), None);
}

#[test]
fn size_empty_struct() {
    common::init();
    let ty = ty::Type::Struct {
        name: None,
        packed: false,
        tys: vec![],
    };
    assert_eq!(ty.size(), 0);
}

#[test]
fn alignment_empty_struct() {
    common::init();
    let ty = ty::Type::Struct {
        name: None,
        packed: false,
        tys: vec![],
    };
    assert_eq!(ty.alignment(), 1);
}

#[test]
fn offset_of_empty_struct() {
    common::init();
    let ty = ty::Type::Struct {
        name: None,
        packed: false,
        tys: vec![],
    };
    assert_eq!(ty.offset_of(0), None);
    assert_eq!(ty.offset_of(1), None);
}

#[test]
fn size_packed_empty_struct() {
    common::init();
    let ty = ty::Type::Struct {
        name: None,
        packed: true,
        tys: vec![],
    };
    assert_eq!(ty.size(), 0);
}

#[test]
fn alignment_packed_empty_struct() {
    common::init();
    let ty = ty::Type::Struct {
        name: None,
        packed: true,
        tys: vec![],
    };
    assert_eq!(ty.alignment(), 1);
}

#[test]
fn offset_of_packed_empty_struct() {
    common::init();
    let ty = ty::Type::Struct {
        name: None,
        packed: true,
        tys: vec![],
    };
    assert_eq!(ty.offset_of(0), None);
    assert_eq!(ty.offset_of(1), None);
}

#[test]
fn size_struct() {
    common::init();
    let tys = vec![
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 64 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
    ];
    let ty = ty::Type::Struct {
        name: None,
        packed: false,
        tys: tys.clone(),
    };

    let mut expected_size = tys[0].as_ref().size();

    let reminder = expected_size % tys[1].as_ref().alignment();
    if reminder != 0 {
        expected_size += tys[1].as_ref().alignment() - reminder;
    }
    expected_size += tys[1].as_ref().size();

    let reminder = expected_size % tys[2].as_ref().alignment();
    if reminder != 0 {
        expected_size += tys[2].as_ref().alignment() - reminder;
    }
    expected_size += tys[2].as_ref().size();

    assert_eq!(ty.size(), expected_size);
}

#[test]
fn alignment_struct() {
    common::init();
    let tys = vec![
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 64 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
    ];
    let ty = ty::Type::Struct {
        name: None,
        packed: false,
        tys: tys.clone(),
    };
    assert_eq!(
        ty.alignment(),
        tys.iter().map(|e| e.as_ref().size()).max().unwrap()
    );
}

#[test]
fn offset_of_struct() {
    common::init();
    let tys = vec![
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 64 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
    ];
    let ty = ty::Type::Struct {
        name: None,
        packed: false,
        tys: tys.clone(),
    };

    let mut offset = 0;
    assert_eq!(ty.offset_of(0), Some(offset));

    offset += tys[0].as_ref().size();
    let reminder = offset % tys[1].as_ref().alignment();
    if reminder != 0 {
        offset += tys[1].as_ref().alignment() - reminder;
    }
    assert_eq!(ty.offset_of(1), Some(offset));

    offset += tys[1].as_ref().size();
    let reminder = offset % tys[2].as_ref().alignment();
    if reminder != 0 {
        offset += tys[2].as_ref().alignment() - reminder;
    }
    assert_eq!(ty.offset_of(2), Some(offset));
}

#[test]
fn size_packed_struct() {
    common::init();
    let tys = vec![
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 64 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
    ];
    let ty = ty::Type::Struct {
        name: None,
        packed: true,
        tys: tys.clone(),
    };
    assert_eq!(ty.size(), tys.iter().map(|e| e.as_ref().size()).sum());
}

#[test]
fn alignment_packed_struct() {
    common::init();
    let tys = vec![
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 64 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
    ];
    let ty = ty::Type::Struct {
        name: None,
        packed: true,
        tys: tys.clone(),
    };
    assert_eq!(
        ty.alignment(),
        tys.iter().map(|e| e.as_ref().size()).max().unwrap()
    );
}

#[test]
fn offset_of_packed_struct() {
    common::init();
    let tys = vec![
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 64 }),
        ty::TypeInternalRef::new(ty::Type::Integer { width: 8 }),
    ];
    let ty = ty::Type::Struct {
        name: None,
        packed: true,
        tys: tys.clone(),
    };

    let mut offset = 0;
    assert_eq!(ty.offset_of(0), Some(offset));

    offset += tys[0].as_ref().size();
    assert_eq!(ty.offset_of(1), Some(offset));

    offset += tys[1].as_ref().size();
    assert_eq!(ty.offset_of(2), Some(offset));
}
