-- A signal must have a fully constrained subtype (LRM 6.4.2.3).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: signal work.e(a).taps : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:56..66: error[DT0311]: a signal must have a fully constrained subtype, and bit_vector is not fully constrained here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal taps : bit_vector;
begin
end;
