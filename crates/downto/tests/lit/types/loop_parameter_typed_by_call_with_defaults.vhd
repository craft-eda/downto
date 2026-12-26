-- The parameter of a loop is typed also where a bound calls a function and
-- leaves parameters to their defaults (LRM 5.3.2.2, 9.3.4, 10.10), by its
-- name alone, with positional or with named association. Where such a function
-- returns an array, the expressions in parentheses can be the actuals of the
-- call or the index values of its result (LRM 8.1, 8.4): only an element is
-- of a discrete type here.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: loop-parameter work.top(a).process#1.loop.i : std.standard.integer
-- CHECK: loop-parameter work.top(a).process#1.loop.j : std.standard.integer
-- CHECK: loop-parameter work.top(a).process#1.loop.k : std.standard.boolean
-- CHECK: loop-parameter work.top(a).process#1.loop.l : std.standard.integer
-- CHECK: loop-parameter work.top(a).process#1.loop.m : std.standard.integer
-- FILE: t.vhd
package p is
  type iv is array (integer range <>) of integer;
  function f (a : integer := 0; b : integer := 0) return iv;
  function g (a : integer := 0) return iv;
  function h (a : integer := 0; b : integer := 0) return boolean;
  function h (a : integer := 0; b : integer := 0) return integer;
end package;
use work.p.all;
entity top is
end entity;
architecture a of top is
begin
  process
  begin
    for i in 0 to f(1) loop
    end loop;
    for j in 0 to g(1) loop
    end loop;
    for k in false to h loop
    end loop;
    for l in 0 to h loop
    end loop;
    for m in 0 to h(b => 2) loop
    end loop;
    wait;
  end process;
end architecture;
