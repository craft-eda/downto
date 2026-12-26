-- A function of a package instance passed to a design entity can call one of
-- the instance passed to the block that declares it, and so on: each such
-- call nests an evaluation, which has a limit of 16. In the instance n levels
-- down c adds 1 + the k of each block above, 20 + 19 + ..., to 1 + 4; past
-- the limit it is unknown, with the warning DT0408 (LRM 6.5.5, 14.3.3.5).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: constant c : natural = 5
-- CHECK: constant c : natural = 26
-- CHECK: constant c : natural = 46
-- CHECK: constant c : natural = 65
-- CHECK: constant c : natural = 83
-- CHECK: constant c : natural = 100
-- CHECK: constant c : natural = 116
-- CHECK: constant c : natural = 131
-- CHECK: constant c : natural = 145
-- CHECK: constant c : natural = 158
-- CHECK: constant c : natural = 170
-- CHECK: constant c : natural = 181
-- CHECK: constant c : natural = 191
-- CHECK: constant c : natural = 200
-- CHECK: constant c : natural = 208
-- CHECK: constant c : natural = 215
-- CHECK: constant c : ?
-- CHECK: warning[DT0408]: evaluation stopped: more than 16 calls nested through package instances passed to other blocks, in the call of g (in instance :top:m
-- FILE: t.vhd
package h is
  generic (k : natural; function f (x : natural) return natural);
  function g (x : natural) return natural;
end package;
package body h is
  function g (x : natural) return natural is
  begin
    return f(x) + k;
  end function;
end package body;
package s is
  function same (x : natural) return natural;
end package;
package body s is
  function same (x : natural) return natural is
  begin
    return x;
  end function;
end package body;
package gh is new work.h generic map (k => 4, f => work.s.same);
entity e is
  generic (package p is new work.h generic map (<>); d : natural);
end entity;
architecture a of e is
  function lf (x : natural) return natural is
  begin
    return p.g(x) + 1;
  end function;
  package l is new work.h generic map (k => d, f => lf);
  constant c : natural := p.g(1);
begin
  r : if d > 0 generate
    u : entity work.e generic map (p => l, d => d - 1);
  end generate;
end architecture;
entity top is
end entity;
architecture a of top is
begin
  m : entity work.e generic map (p => work.gh, d => 20);
end architecture;
