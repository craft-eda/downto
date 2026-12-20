-- A type and a subtype with the same identifier in one region are homographs
-- (LRM 12.3) and so a duplicate declaration.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 54..61 integer -> std.standard.integer@type
-- CHECK-NEXT: e.vhd:49..50: error[DT0208]: t is already declared in this declarative region
-- CHECK-NEXT: e.vhd:20..21: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  type t is range 0 to 1;
  subtype t is integer;
end package;
