-- A reference to IEEE.IEEE_BIT_CONTEXT makes library IEEE and the
-- declarations of NUMERIC_BIT visible, and not those of STD_LOGIC_1164 (LRM
-- 13.4, 16.9).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: ieee_bit_context -> ieee.ieee_bit_context@context
-- CHECK: unsigned -> ieee.numeric_bit.unsigned@
-- CHECK: e.vhd:{{[0-9.]+}}: error[DT0206]
-- CHECK-NOT: error
-- FILE: e.vhd
library ieee;
context ieee.ieee_bit_context;
entity e is
  port (q : out unsigned(7 downto 0); s : in std_ulogic);
end entity;
