-- Under --strict, an aggregate with others that is itself the expression
-- of a place of LRM 9.3.3.3 reports nothing, and neither does the operand
-- of a qualified expression inside the parentheses that belong to it (i),
-- a parenthesised aggregate without others, a parenthesised string
-- literal, or a subaggregate of a two-dimensional aggregate (k).
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: variable work.p(body).f.v : work.p.word (base std.standard.bit_vector)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype word is bit_vector(0 to 3);
  type grid is array (0 to 1, 0 to 1) of bit;
  constant c1 : word := (others => '0');
  constant c3 : word := word'((others => '0'));
  constant c4 : grid := ((others => '0'), "01");
  constant c5 : word := ((x"5"));
  constant c6 : word := (("0101"));
  function f (w : word) return word;
  attribute tag : word;
  attribute tag of f : function is (others => '1');
end;
package body p is
  function f (w : word) return word is
    variable v : word;
  begin
    v := (others => '1');
    v := f((others => '0'));
    v := ((0 => '1', 1 to 3 => '0'));
    return (others => '0');
  end;
end;
use work.p.all;
entity e is
  generic (gw : word := (others => '0'));
  port (pw : in word := (others => '0'));
end;
architecture a of e is
  signal s : word := (others => '0');
begin
  s <= (others => '1');
end;
