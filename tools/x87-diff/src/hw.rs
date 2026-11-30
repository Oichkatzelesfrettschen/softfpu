// Runs one x87 instruction sequence on the host FPU and captures the whole
// architectural result with FNSAVE. FNSAVE is a no-wait instruction, so it
// reads the status word and the registers even when an unmasked exception is
// pending, and it leaves the FPU initialized for the next case.

use core::arch::asm;

/// The state that FNSAVE stores in its 32-bit protected-mode layout.
pub struct Hw {
    pub sw: u16,
    pub st: [[u8; 10]; 8],
    pub mem: [u8; 10],
}

impl Hw {
    fn parse(save: &[u8; 108], mem: [u8; 10]) -> Hw {
        let mut st = [[0u8; 10]; 8];
        for (i, r) in st.iter_mut().enumerate() {
            r.copy_from_slice(&save[28 + 10 * i..38 + 10 * i]);
        }
        Hw {
            sw: u16::from_le_bytes([save[4], save[5]]),
            st,
            mem,
        }
    }
}

// Loads the control word, runs the template lines, and saves the state. The
// operands are `{a}`, `{b}` and `{m}`: pointers to 10-byte buffers.
macro_rules! sequence {
    ($name:ident, $($line:literal),+) => {
        pub fn $name(cw: u16, a: [u8; 10], b: [u8; 10], m: [u8; 10]) -> Hw {
            let mut save = [0u8; 108];
            let (cw, mut mem) = (cw, m);
            // SAFETY: each pointer names a live buffer of at least the size
            // the instruction reads or writes (10 bytes, 2 bytes, 108 bytes).
            unsafe {
                asm!(
                    "/* {a} {b} {m} */",
                    "fninit",
                    "fldcw word ptr [{cw}]",
                    $($line,)+
                    "fnsave [{s}]",
                    cw = in(reg) &cw,
                    a = in(reg) &a,
                    b = in(reg) &b,
                    m = in(reg) &mut mem,
                    s = in(reg) &mut save,
                    out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
                    out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _,
                    options(nostack),
                );
            }
            Hw::parse(&save, mem)
        }
    };
}

// Binary and unary arithmetic: ST(1) = b, ST(0) = a.
sequence!(
    fscale,
    "fld tbyte ptr [{b}]",
    "fld tbyte ptr [{a}]",
    "fscale"
);
sequence!(fxtract, "fld tbyte ptr [{a}]", "fxtract");
sequence!(fprem, "fld tbyte ptr [{b}]", "fld tbyte ptr [{a}]", "fprem");
sequence!(
    fprem1,
    "fld tbyte ptr [{b}]",
    "fld tbyte ptr [{a}]",
    "fprem1"
);
sequence!(fsin, "fld tbyte ptr [{a}]", "fsin");
sequence!(fcos, "fld tbyte ptr [{a}]", "fcos");
sequence!(fsincos, "fld tbyte ptr [{a}]", "fsincos");
sequence!(fptan, "fld tbyte ptr [{a}]", "fptan");
sequence!(f2xm1, "fld tbyte ptr [{a}]", "f2xm1");
sequence!(fyl2x, "fld tbyte ptr [{b}]", "fld tbyte ptr [{a}]", "fyl2x");
sequence!(
    fyl2xp1,
    "fld tbyte ptr [{b}]",
    "fld tbyte ptr [{a}]",
    "fyl2xp1"
);
sequence!(
    fpatan,
    "fld tbyte ptr [{b}]",
    "fld tbyte ptr [{a}]",
    "fpatan"
);
sequence!(fbstp, "fld tbyte ptr [{a}]", "fbstp tbyte ptr [{m}]");
sequence!(fbld, "fbld tbyte ptr [{m}]");
sequence!(fxam, "fld tbyte ptr [{a}]", "fxam");
sequence!(
    fcom,
    "fld tbyte ptr [{b}]",
    "fld tbyte ptr [{a}]",
    "fcom st(1)"
);
sequence!(
    fucom,
    "fld tbyte ptr [{b}]",
    "fld tbyte ptr [{a}]",
    "fucom st(1)"
);
sequence!(ftst, "fld tbyte ptr [{a}]", "ftst");
sequence!(frndint, "fld tbyte ptr [{a}]", "frndint");
sequence!(fld1, "fld1");
sequence!(fldl2t, "fldl2t");
sequence!(fldl2e, "fldl2e");
sequence!(fldpi, "fldpi");
sequence!(fldlg2, "fldlg2");
sequence!(fldln2, "fldln2");
sequence!(fldz, "fldz");
sequence!(fabs, "fld tbyte ptr [{a}]", "fabs");
sequence!(fchs, "fld tbyte ptr [{a}]", "fchs");
