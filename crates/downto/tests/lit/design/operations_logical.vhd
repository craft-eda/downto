-- The logical, shift and condition operators of BIT, BOOLEAN and arrays of
-- them are predefined, those with one operand the reductions, and so are the
-- functions that detect an edge of a BIT (DS-11, LRM 5.2.6, 9.2.2, 9.2.4,
-- 9.2.9).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: x1 <= (a nand b) : type {{[0-9]+}}
-- CHECK: x2 <= (nor v) : type {{[0-9]+}}
-- CHECK: t1 <= (p xnor q) : type {{[0-9]+}}
-- CHECK: t2 <= (xor f) : type {{[0-9]+}}
-- CHECK: v1 <= (v and w) : type {{[0-9]+}}
-- CHECK: v2 <= (a or w) : type {{[0-9]+}}
-- CHECK: v3 <= (not v) : type {{[0-9]+}}
-- CHECK: v4 <= (v sra n) : type {{[0-9]+}}
-- CHECK: g <= (f rol 1) : type {{[0-9]+}}
-- CHECK: if (?? a) : type {{[0-9]+}}
-- CHECK: x3 <= '1'
-- CHECK: x3 <= '0'
-- CHECK: t3 <= falling_edge(a) : type {{[0-9]+}}
-- FILE: t.vhd
entity top is
  port (a, b : in bit; p, q : in boolean; v, w : in bit_vector(3 downto 0); n : in integer);
end entity;
architecture rtl of top is
  type flags is array (natural range <>) of boolean;
  signal x1, x2, x3 : bit;
  signal t1, t2, t3 : boolean;
  signal v1, v2, v3, v4 : bit_vector(3 downto 0);
  signal f, g : flags(0 to 1);
begin
  x1 <= a nand b;
  x2 <= nor v;
  t1 <= p xnor q;
  t2 <= xor f;
  v1 <= v and w;
  v2 <= a or w;
  v3 <= not v;
  v4 <= v sra n;
  g <= f rol 1;
  x3 <= '1' when a else '0';
  t3 <= falling_edge(a);
end architecture;
