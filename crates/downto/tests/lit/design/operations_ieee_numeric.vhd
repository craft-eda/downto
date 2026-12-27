-- The packages for arithmetic: each overload is named by its signature, with
-- the types of its own package (DS-11, LRM 16.8.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: u1 <= ieee.numeric_std."+"[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned](u, 1) as type {{[0-9]+}}
-- CHECK: u2 <= ieee.numeric_std."+"[ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned return ieee.numeric_std.unresolved_unsigned](u, u) as type {{[0-9]+}}
-- CHECK: u3 <= ieee.numeric_std.to_unsigned[std.standard.integer, std.standard.integer return ieee.numeric_std.unresolved_unsigned](n, 4) as type {{[0-9]+}}
-- CHECK: u4 <= ieee.numeric_std.resize[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned](u, 8) as type {{[0-9]+}}
-- CHECK: s1 <= ieee.numeric_std.resize[ieee.numeric_std.unresolved_signed, std.standard.integer return ieee.numeric_std.unresolved_signed](s, 8) as type {{[0-9]+}}
-- CHECK: b1 <= ieee.numeric_bit."+"[ieee.numeric_bit.unsigned, std.standard.integer return ieee.numeric_bit.unsigned](b, 1) as type {{[0-9]+}}
-- CHECK: v1 <= ieee.numeric_std_unsigned."+"[ieee.std_logic_1164.std_ulogic_vector, std.standard.integer return ieee.std_logic_1164.std_ulogic_vector](v, 1) as type {{[0-9]+}}
-- CHECK: x1 <= ieee.numeric_bit_unsigned."+"[std.standard.bit_vector, std.standard.integer return std.standard.bit_vector](x, 1) as type {{[0-9]+}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (u : in ieee.numeric_std.unsigned(3 downto 0); s : in ieee.numeric_std.signed(3 downto 0);
        b : in ieee.numeric_bit.unsigned(3 downto 0); v : in std_logic_vector(3 downto 0);
        x : in bit_vector(3 downto 0); n : in natural);
end entity;
architecture rtl of top is
  signal u1, u2, u3 : ieee.numeric_std.unsigned(3 downto 0);
  signal u4 : ieee.numeric_std.unsigned(7 downto 0);
  signal s1 : ieee.numeric_std.signed(7 downto 0);
  signal b1 : ieee.numeric_bit.unsigned(3 downto 0);
  signal v1 : std_logic_vector(3 downto 0);
  signal x1 : bit_vector(3 downto 0);
begin
  one : block
    use ieee.numeric_std.all;
  begin
    u1 <= u + 1;
    u2 <= u + u;
    u3 <= to_unsigned(n, 4);
    u4 <= resize(u, 8);
    s1 <= resize(s, 8);
  end block;
  two : block
    use ieee.numeric_bit.all;
  begin
    b1 <= b + 1;
  end block;
  three : block
    use ieee.numeric_std_unsigned.all;
  begin
    v1 <= v + 1;
  end block;
  four : block
    use ieee.numeric_bit_unsigned.all;
  begin
    x1 <= x + 1;
  end block;
end architecture;
