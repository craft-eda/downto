-- The forms of an operation in JSON: an operator by its number of operands,
-- another predefined operation by its designator, and a subprogram of an IEEE
-- package by its declaration with the type marks of its parameters and result
-- (DS-1, DS-11).
-- RUN: downto design --top work.top --format=json t.vhd 2>&1 | FileCheck %s
-- CHECK: {"operation":{"binary":"match_eq"}
-- CHECK-SAME: {"operation":{"unary":"xnor"}
-- CHECK-SAME: {"operation":{"predefined":"maximum"}
-- CHECK-SAME: {"operation":{"package":{"declaration":7,"parameters":[2],"result":6}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (v, w : in std_ulogic_vector(1 downto 0); a : in bit_vector(1 downto 0); i : in integer);
end entity;
architecture rtl of top is
  signal m, n : std_ulogic;
  signal b : bit;
  signal j : integer;
begin
  m <= v ?= w;
  b <= xnor a;
  j <= maximum(i, 3);
  n <= to_x01(m);
end architecture;
