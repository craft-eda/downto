-- In the full listing the order covers the bundled units: STANDARD first, each body after its package.
-- RUN: downto units --list-bundled e.vhd | FileCheck %s
-- CHECK: order std.standard
-- CHECK: order std.textio
-- CHECK: order ieee.std_logic_1164
-- CHECK: order ieee.numeric_std
-- CHECK: order ieee.numeric_std body
-- FILE: e.vhd
entity e is
end;
