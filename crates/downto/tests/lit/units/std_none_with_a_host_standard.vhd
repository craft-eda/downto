-- With --std=none the host may supply STD itself; STANDARD is analysed first.
-- RUN: downto units --std=none e.vhd std=standard.vhd | FileCheck %s
-- CHECK: std.standard package standard.vhd:0..24
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: order std.standard
-- CHECK-NEXT: order work.e
-- CHECK-NOT: {{[a-z]+}}
-- FILE: standard.vhd
package standard is
end;
-- FILE: e.vhd
entity e is
end;
