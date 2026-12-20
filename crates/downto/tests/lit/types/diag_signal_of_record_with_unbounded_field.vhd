-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).frame : record (len, payload)
-- CHECK-NEXT: implicit "=" [work.e(a).frame, work.e(a).frame return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).frame, work.e(a).frame return std.standard.boolean]
-- CHECK-NEXT: field work.e(a).frame.len : std.standard.natural (base std.standard.integer)
-- CHECK-NEXT: field work.e(a).frame.payload : std.standard.bit_vector
-- CHECK-NEXT: signal work.e(a).held : work.e(a).frame
-- CHECK-NEXT: t.vhd:138..143: error[DT0311]: a signal must have a fully constrained subtype, and frame is not fully constrained here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  type frame is record
    len : natural;
    payload : bit_vector;
  end record;
  signal held : frame;
begin
end;
