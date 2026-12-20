-- Every type declaration except incomplete and protected ones is followed by its implicit operations.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 type e enumeration
-- CHECK-NEXT: 1 literal a
-- CHECK-NEXT: 2 literal b
-- CHECK-NEXT: 3 implicit e
-- CHECK-NEXT: 4 type i range (to 0 9)
-- CHECK-NEXT: 5 implicit i
-- CHECK-NEXT: 6 type f range (to 0.0 1.0)
-- CHECK-NEXT: 7 implicit f
-- CHECK-NEXT: 8 type ph physical (to 0 9)
-- CHECK-NEXT: 9 unit u primary
-- CHECK-NEXT: 10 implicit ph
-- CHECK-NEXT: 11 type arr array (natural range <>) of (subtype bit)
-- CHECK-NEXT: 12 implicit arr
-- CHECK-NEXT: 13 type rec record
-- CHECK-NEXT: 0 field x : (subtype bit)
-- CHECK-NEXT: 14 implicit rec
-- CHECK-NEXT: 15 type node incomplete
-- CHECK-NEXT: 16 type ptr access (subtype node)
-- CHECK-NEXT: 17 implicit ptr
-- CHECK-NEXT: 18 type ft file of integer
-- CHECK-NEXT: 19 implicit ft
-- CHECK-NEXT: 20 type node record
-- CHECK-NEXT: 0 field next_node : (subtype ptr)
-- CHECK-NEXT: 21 implicit node
-- CHECK-NEXT: 22 type pt protected
-- CHECK-NEXT: 23 subtype s is (subtype i (range (to 0 3)))
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type e is (a, b);
  type i is range 0 to 9;
  type f is range 0.0 to 1.0;
  type ph is range 0 to 9 units u; end units;
  type arr is array (natural range <>) of bit;
  type rec is record x : bit; end record;
  type node;
  type ptr is access node;
  type ft is file of integer;
  type node is record next_node : ptr; end record;
  type pt is protected end protected;
  subtype s is i range 0 to 3;
end package;
