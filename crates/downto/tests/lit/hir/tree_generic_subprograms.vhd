-- Generic subprograms and subprogram instantiations.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 function id generic return t [mark t]
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 type t
-- CHECK-NEXT: 1 implicit t
-- CHECK-NEXT: 1 parameters
-- CHECK-NEXT: 0 constant x in : (subtype t) [mark t]
-- CHECK-NEXT: 1 function id_int instance of id generic map ((=> t integer))
-- CHECK-NEXT: 2 procedure swap generic
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 type t
-- CHECK-NEXT: 1 implicit t
-- CHECK-NEXT: 1 parameters
-- CHECK-NEXT: 0 variable a inout : (subtype t) [mark t] [name 1 of 2]
-- CHECK-NEXT: 1 variable b inout : (subtype t) [mark t] [name 2 of 2]
-- CHECK-NEXT: 3 procedure swap_bit instance of swap [bit, bit] generic map ((=> t bit)) [signature bit, bit]
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  function id generic (type t) parameter (x : t) return t;
  function id_int is new id generic map (t => integer);
  procedure swap generic (type t) (a, b : inout t);
  procedure swap_bit is new swap [bit, bit] generic map (t => bit);
end package;
