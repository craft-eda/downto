-- With --std=none the host may supply STD itself; STANDARD is analysed first, before units that sort earlier.
-- RUN: downto units --std=none alpha=e.vhd std=standard.vhd | FileCheck %s
-- CHECK: alpha.e entity
-- CHECK-NEXT: std.standard package standard.vhd:0..24
-- CHECK-NEXT: order std.standard
-- CHECK-NEXT: order alpha.e
-- CHECK-NOT: {{[a-z]+}}
-- FILE: standard.vhd
package standard is
end;
-- FILE: e.vhd
entity e is
end;
