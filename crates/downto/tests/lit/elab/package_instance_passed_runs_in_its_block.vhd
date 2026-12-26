-- A package instance keeps the block that declares it wherever it is passed:
-- to a design entity directly, by default or by a configuration
-- specification, to a block, from a generated block, and on from a design
-- entity it was passed to (LRM 6.5.5, 7.3.2, 7.3.3, 11.2, 14.3.3.5, 14.5.3).
-- Its functions, procedures with variable parameters and defaults of
-- parameters run with the i and k of that block, not with those of leaf.
-- With k = 3: g(1) = fn(1, w) = 1 + 2 + 10 * i + k, and pr(1) gives
-- b = 1 + 100 * i and c = 5 + k, so 1000 * c + b. In the instance of around,
-- own(1) = fn(1, n) with n = i + 4.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: constant i : integer = 0
-- CHECK: direct: work.leaf(a)
-- CHECK: constant r : integer_vector(0 to 2) = (6, 8001, 8)
-- CHECK: passed_on: work.leaf(a)
-- CHECK: constant r : integer_vector(0 to 2) = (6, 8001, 8)
-- CHECK: by_default: work.leaf(a)
-- CHECK: constant r : integer_vector(0 to 2) = (6, 8001, 8)
-- CHECK: configured: work.leaf(a)
-- CHECK: constant r : integer_vector(0 to 2) = (6, 8001, 8)
-- CHECK: b: block
-- CHECK: constant r : integer_vector(0 to 2) = (6, 8001, 8)
-- CHECK: constant i : integer = 1
-- CHECK: direct: work.leaf(a)
-- CHECK: constant r : integer_vector(0 to 2) = (16, 8101, 19)
-- CHECK: passed_on: work.leaf(a)
-- CHECK: constant r : integer_vector(0 to 2) = (16, 8101, 19)
-- CHECK: by_default: work.leaf(a)
-- CHECK: constant r : integer_vector(0 to 2) = (16, 8101, 19)
-- CHECK: configured: work.leaf(a)
-- CHECK: constant r : integer_vector(0 to 2) = (16, 8101, 19)
-- CHECK: b: block
-- CHECK: constant r : integer_vector(0 to 2) = (16, 8101, 19)
-- CHECK-NOT: warning
-- CHECK-NOT: error
-- FILE: t.vhd
package h is
  generic (
    w : natural;
    function fn (x : natural; y : natural := w) return natural;
    procedure proc (a : natural; variable b : inout natural; variable c : out natural));
  function g (x : natural) return natural;
  function pr (x : natural) return natural;
end package;
package body h is
  function g (x : natural) return natural is
  begin
    return fn(x);
  end function;
  function pr (x : natural) return natural is
    variable b : natural := x;
    variable c : natural;
  begin
    proc(5, b, c);
    return 1000 * c + b;
  end function;
end package body;
package around is
  generic (n : natural; function fn (x : natural; y : natural) return natural);
  function own (x : natural) return natural;
end package;
package body around is
  function own (x : natural) return natural is
  begin
    return fn(x, n);
  end function;
end package body;
entity leaf is
  generic (
    package p is new work.h generic map (<>);
    package q is new work.around generic map (<>);
    n : natural);
end entity;
architecture a of leaf is
  constant i : natural := 88;
  constant k : natural := 77;
  function fn (x : natural; y : natural) return natural is
  begin
    return i;
  end function;
  constant r : integer_vector(0 to 2) := (p.g(1), p.pr(1), q.own(1));
begin
  more : if n > 0 generate
    passed_on : entity work.leaf generic map (p => p, q => q, n => n - 1);
  end generate;
end architecture;
entity top is
  generic (k : natural := 3);
end entity;
architecture a of top is
  component leaf is
    generic (
      package p is new work.h generic map (<>);
      package q is new work.around generic map (<>);
      n : natural);
  end component;
  component other is
    generic (
      package p is new work.h generic map (<>);
      package q is new work.around generic map (<>));
  end component;
begin
  generated : for i in 0 to 1 generate
    function fn (x : natural; y : natural) return natural is
    begin
      return x + y + 10 * i + k;
    end function;
    procedure proc (a : natural; variable b : inout natural; variable c : out natural) is
    begin
      b := b + 100 * i;
      c := a + k;
    end procedure;
    package lh is new work.h generic map (w => 2, fn => fn, proc => proc);
    package la is new work.around generic map (n => i + 4, fn => fn);
    for configured : other use entity work.leaf generic map (p => p, q => q, n => 0);
  begin
    direct : entity work.leaf generic map (p => lh, q => la, n => 1);
    by_default : component leaf generic map (p => lh, q => la, n => 0);
    configured : component other generic map (p => lh, q => la);
    b : block
      generic (
        package p is new work.h generic map (<>);
        package q is new work.around generic map (<>));
      generic map (p => lh, q => la);
      constant i : natural := 55;
      constant r : integer_vector(0 to 2) := (p.g(1), p.pr(1), q.own(1));
    begin
    end block;
  end generate;
end architecture;
