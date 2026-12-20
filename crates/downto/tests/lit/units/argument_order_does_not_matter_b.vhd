-- The same files as the _a fixture in analysis order give the same dump.
-- RUN: downto units pkg.vhd ent.vhd body.vhd arch.vhd | FileCheck %s
-- CHECK: work.e entity ent.vhd:16..39
-- CHECK-NEXT: deps work.p
-- CHECK-NEXT: arch rtl arch.vhd:0..48
-- CHECK-NEXT: deps work.e
-- CHECK-NEXT: work.p package pkg.vhd:0..25
-- CHECK-NEXT: body body.vhd:0..35
-- CHECK-NEXT: deps work.p
-- CHECK-NEXT: order work.p
-- CHECK-NEXT: order work.e
-- CHECK-NEXT: order work.e(rtl)
-- CHECK-NEXT: order work.p body
-- FILE: ent.vhd
use work.p.all;
entity e is
end entity;
-- FILE: arch.vhd
architecture rtl of e is
begin
end architecture;
-- FILE: pkg.vhd
package p is
end package;
-- FILE: body.vhd
package body p is
end package body;
