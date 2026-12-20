-- Element names of one record type must be distinct (LRM 5.3.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 40..47 integer -> std.standard.integer@type
-- CHECK-NEXT: 57..60 bit -> std.standard.bit@type
-- CHECK-NEXT: e.vhd:53..54: error[DT0208]: a is already declared in this declarative region
-- CHECK-NEXT: e.vhd:36..37: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  type r is record
    a : integer;
    a : bit;
  end record;
end package;
