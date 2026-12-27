-- The forms of an operation in JSON: an operator by its number of operands,
-- another predefined operation by its designator, and a subprogram of an IEEE
-- package by its declaration with the type marks of its parameters and result
-- (DS-1, DS-11). The quotient of two physical values has the type it is
-- converted to: 13, which is `small`, as an operand of the `<` that the alias
-- names, and 15, universal_integer, where the operator needs no conversion
-- (LRM 9.3.6).
-- RUN: downto design --top work.top --format=json t.vhd 2>&1 | FileCheck %s
-- CHECK: {"base":{"declared":10},"mark":null,"kind":{"integer":{"range":{"static":[0,"to",15]}}}}
-- CHECK-SAME: {"base":"universal_integer"
-- CHECK-SAME: {"operation":{"binary":"match_eq"}
-- CHECK-SAME: {"operation":{"unary":"xnor"}
-- CHECK-SAME: {"operation":{"predefined":"maximum"}
-- CHECK-SAME: {"operation":{"package":{"declaration":9,"parameters":[2],"result":8}}
-- CHECK-SAME: {"type":13,"kind":{"call":{"callee":{"operation":{"binary":"div"}},"object":null,"arguments":[22,23]}}
-- CHECK-SAME: {"type":13,"kind":{"call":{"callee":{"operation":{"binary":"div"}},"object":null,"arguments":[25,26]}}
-- CHECK-SAME: {"type":14,"kind":{"call":{"callee":{"operation":{"binary":"lt"}},"object":null,"arguments":[24,27]}}
-- CHECK-SAME: {"type":15,"kind":{"call":{"callee":{"operation":{"binary":"div"}},"object":null,"arguments":[32,33]}}
-- CHECK-SAME: {"type":15,"kind":{"call":{"callee":{"operation":{"binary":"div"}},"object":null,"arguments":[35,36]}}
-- CHECK-SAME: {"type":14,"kind":{"call":{"callee":{"operation":{"binary":"lt"}},"object":null,"arguments":[34,37]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (v, w : in std_ulogic_vector(1 downto 0); a : in bit_vector(1 downto 0); i : in integer; t, u : in time);
end entity;
architecture rtl of top is
  signal m, n : std_ulogic;
  signal b : bit;
  signal j : integer;
  type small is range 0 to 15;
  alias below is "<" [small, small return boolean];
  signal c, d : boolean;
begin
  m <= v ?= w;
  b <= xnor a;
  j <= maximum(i, 3);
  n <= to_x01(m);
  c <= below(t / 1 ns, u / 1 ns);
  d <= t / 1 ns < u / 1 ns;
end architecture;
