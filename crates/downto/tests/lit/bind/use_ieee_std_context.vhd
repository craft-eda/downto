-- A reference to IEEE.IEEE_STD_CONTEXT makes library IEEE and the
-- declarations of STD_LOGIC_1164 and NUMERIC_STD visible (LRM 13.4, 16.9).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: ieee_std_context -> ieee.ieee_std_context@context
-- CHECK: std_ulogic -> ieee.std_logic_1164.std_ulogic@type
-- CHECK: unsigned -> ieee.numeric_std.unsigned@
-- CHECK: ieee -> ieee@library
-- CHECK-NEXT: {{[0-9.]+}} numeric_std -> ieee.numeric_std@package
-- CHECK-NOT: unresolved
-- FILE: e.vhd
library ieee;
context ieee.ieee_std_context;
entity e is
  port (d : in std_ulogic; q : out unsigned(7 downto 0));
end entity;
architecture a of e is
  constant k : natural := ieee.numeric_std.to_integer(unsigned'("101"));
begin
end architecture;
