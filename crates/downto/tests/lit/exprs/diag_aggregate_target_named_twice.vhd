-- No signal is identified by more than one element of an aggregate target
-- (LRM 10.5.2.1); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 82..88 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 82..83 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 87..88 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 99..105 (s, s) : std.standard.bit_vector
-- CHECK-NEXT: 100..101 s : std.standard.bit
-- CHECK-NEXT: 103..104 s : error
-- CHECK-NEXT: 109..110 w : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:103..104: error[DT0321]: s is identified by more than one element of the aggregate target
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal s : bit;
  signal w : bit_vector(0 to 1);
begin
  (s, s) <= w;
end;
