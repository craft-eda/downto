-- The generic function that a formal names is the one of its designator that
-- the actual conforms to (LRM 6.5.7.2, 12.3, 12.5), in the map of an entity, a
-- block and a component, for profiles that differ in the number or in the
-- types of the parameters, the types as they are in the instance.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NOT: DT
-- FILE: t.vhd
entity sub is
  generic (function "-"(l, r : integer) return integer;
           function "-"(l : integer) return integer);
  port (a, b : in integer; d, n : out integer);
end entity;
architecture x of sub is
begin
  d <= a - b;
  n <= -b;
end architecture;
entity two is
  generic (type t1; type t2;
           function "+"(l, r : t1) return t1;
           function "+"(l, r : t2) return t2);
  port (a : in t1; b : in t2; c : out t1; d : out t2);
end entity;
architecture x of two is
begin
  c <= a + a;
  d <= b + b;
end architecture;
entity top is
  port (a, b : in integer; r : in bit; d, n : out integer_vector(0 to 3); s : out bit);
end entity;
architecture rtl of top is
  component sub is
    generic (function "-"(l : integer) return integer;
             function "-"(l, r : integer) return integer);
    port (a, b : in integer; d, n : out integer);
  end component;
begin
  u0 : entity work.sub generic map ("-" => "abs", "-" => "*") port map (a, b, d(0), n(0));
  u1 : entity work.two generic map (integer, bit, "+" => "xor", "+" => "mod")
    port map (a, r, d(1), s);
  u2 : component sub generic map ("-" => "abs", "-" => "*") port map (a, b, d(2), n(2));
  b3 : block
    generic (function "-"(l, r : integer) return integer;
             function "-"(l : integer) return integer);
    generic map ("-" => "abs", "-" => "*");
  begin
    d(3) <= a - b;
    n(3) <= -b;
  end block;
  n(1) <= 0;
end architecture;
