-- RISING_EDGE and FALLING_EDGE are predefined for BIT and BOOLEAN signals
-- (LRM 16.3), and for no other type of STANDARD.
-- RUN: downto types --overloads rising_edge --overloads falling_edge t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: signal work.p.b : std.standard.bit
-- CHECK-NEXT: signal work.p.c : std.standard.boolean
-- CHECK-NEXT: constant work.p.r : std.standard.boolean
-- CHECK-NEXT: overloads rising_edge
-- CHECK-NEXT: visible implicit rising_edge of std.standard.bit [std.standard.bit return std.standard.boolean]
-- CHECK-NEXT: visible implicit rising_edge of std.standard.boolean [std.standard.boolean return std.standard.boolean]
-- CHECK-NEXT: overloads falling_edge
-- CHECK-NEXT: visible implicit falling_edge of std.standard.bit [std.standard.bit return std.standard.boolean]
-- CHECK-NEXT: visible implicit falling_edge of std.standard.boolean [std.standard.boolean return std.standard.boolean]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  signal b : bit;
  signal c : boolean;
  constant r : boolean := rising_edge(b) or falling_edge(c);
end;
