-- Values of record and array types assigned to aggregate targets (LRM
-- 10.5.2.1, 10.6.2.1): of a name, an operator, a string literal, a qualified
-- expression, and a call of a function that is overloaded with one of a scalar
-- type. As the type is composite, the call can be only the composite one.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  type pair is record i, j : integer; end record;
  type ints is array (0 to 1) of integer;
  type nest is record p : pair; b : bit; end record;
  signal s, t : bit;
  signal v : bit_vector(0 to 1);
  signal w : bit_vector(0 to 3);
  signal hi, lo : bit_vector(0 to 1);
  signal b : boolean;
  function f return integer is begin return 1; end function;
  function f return pair is begin return (1, 2); end function;
  function g(x : bit) return ints is begin return (1, 2); end function;
  function g(x : integer) return integer is begin return x; end function;
begin
  (s, t) <= v;
  (hi, lo) <= w;
  (hi, lo) <= not w;
  (s, t) <= v when b else bit_vector'("10");
  with b select (s, t) <= v when true, not v when others;
  process
    variable p, q : integer;
    variable c, d : bit;
    variable r : pair;
    variable n : nest;
  begin
    (p, q) := r;
    (i => p, j => q) := r;
    (p, q) := f;
    (p, q) := g('1');
    (p, q) := ints'(3, 4);
    (r, c) := n;
    (c, d) := v;
    (1 => c, 0 => d) := v;
    (c, d) := "10";
    (c, d) := bit_vector'("10");
    (p, q) := r when b else f;
    wait;
  end process;
end architecture;
