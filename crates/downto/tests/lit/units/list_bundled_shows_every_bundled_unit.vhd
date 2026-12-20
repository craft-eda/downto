-- --list-bundled prints the bundled units in full under virtual paths.
-- RUN: downto units --list-bundled e.vhd | FileCheck %s
-- CHECK-NOT: bundled
-- CHECK: ieee.fixed_pkg package instance of ieee.fixed_generic_pkg <ieee>/fixed_pkg.vhdl:{{[0-9]+}}..{{[0-9]+}}
-- CHECK: ieee.numeric_std package <ieee>/numeric_std.vhdl:{{[0-9]+}}..{{[0-9]+}}
-- CHECK-NEXT: deps ieee.std_logic_1164 std.textio
-- CHECK-NEXT: body <ieee>/numeric_std-body.vhdl:{{[0-9]+}}..{{[0-9]+}}
-- CHECK-NEXT: deps ieee.numeric_std
-- CHECK: std.env package <std>/env.vhd:{{[0-9]+}}..{{[0-9]+}}
-- CHECK: std.standard package <std>/standard.vhd:{{[0-9]+}}..{{[0-9]+}}
-- CHECK-NEXT: std.textio package <std>/textio.vhd:{{[0-9]+}}..{{[0-9]+}}
-- CHECK: work.e entity e.vhd:0..16
-- FILE: e.vhd
entity e is
end;
