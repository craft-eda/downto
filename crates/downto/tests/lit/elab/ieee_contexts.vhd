-- Designs under the standard context declarations (LRM 16.9) elaborate with
-- the types and functions of the packages they name.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: constant n : natural = 5
-- CHECK: b: work.bits(rtl)
-- CHECK: constant m : natural = 6
-- FILE: t.vhd
library ieee;
context ieee.ieee_bit_context;
entity bits is
  port (d : in unsigned(3 downto 0));
end entity;
architecture rtl of bits is
  constant m : natural := to_integer(unsigned'("0110"));
begin
end architecture;

library ieee;
context ieee.ieee_std_context;
entity top is
end entity;
architecture rtl of top is
  constant n : natural := to_integer(unsigned'("0101"));
  signal s : std_ulogic_vector(3 downto 0);
begin
  b : entity work.bits port map (d => "0000");
end architecture;
