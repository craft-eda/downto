-- The operators of integer, floating-point and physical types. The operands
-- tell the operations of one designator apart. The quotient of two physical
-- values is a universal integer, and stays one as the operand of an integer
-- operation, to whose type it is converted implicitly (DS-11, LRM 9.2.5 to
-- 9.2.8, 9.3.6, 9.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: s1 <= (s2 + 1) : type {{[0-9]+}}
-- CHECK: i1 <= ((i mod j) - (- i)) : type {{[0-9]+}}
-- CHECK: i2 <= ((abs i) ** 2) : type {{[0-9]+}}
-- CHECK: i3 <= (t / d) : type {{[0-9]+}}
-- CHECK: i4 <= ((t / d) + i) : type {{[0-9]+}}
-- CHECK: r1 <= ((r * 2.0) / r) : type {{[0-9]+}}
-- CHECK: t1 <= (3 * t) : type {{[0-9]+}}
-- CHECK: t2 <= (t * r) : type {{[0-9]+}}
-- CHECK: t3 <= (t / j) : type {{[0-9]+}}
-- CHECK: t4 <= (t rem d) : type {{[0-9]+}}
-- FILE: t.vhd
entity top is
  port (i, j : in integer; r : in real; t, d : in time);
end entity;
architecture rtl of top is
  type small is range 0 to 100;
  signal s1, s2 : small;
  signal i1, i2, i3, i4 : integer;
  signal r1 : real;
  signal t1, t2, t3, t4 : time;
begin
  s1 <= s2 + 1;
  i1 <= i mod j - (-i);
  i2 <= (abs i) ** 2;
  i3 <= t / d;
  i4 <= t / d + i;
  r1 <= r * 2.0 / r;
  t1 <= 3 * t;
  t2 <= t * r;
  t3 <= t / j;
  t4 <= t rem d;
end architecture;
