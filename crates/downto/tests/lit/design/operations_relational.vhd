-- The relational operators of every type but files and protected types are
-- predefined, also those of the logic types. The matching ones are those of
-- BIT, STD_ULOGIC and arrays of them, with a result of the type of the
-- operands or their elements; for UNSIGNED the package NUMERIC_STD declares
-- them (DS-11, LRM 9.2.3, 16.7, 16.8).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: c1 <= (s >= t) : type {{[0-9]+}}
-- CHECK: c2 <= (p = q) : type {{[0-9]+}}
-- CHECK: c3 <= (v /= w) : type {{[0-9]+}}
-- CHECK: c4 <= (x < y) : type {{[0-9]+}}
-- CHECK: c5 <= ieee.numeric_std."="[ieee.numeric_std.unresolved_unsigned, std.standard.integer return std.standard.boolean](u, 3) : type {{[0-9]+}}
-- CHECK: m1 <= (a ?= b) : type {{[0-9]+}}
-- CHECK: m2 <= (v ?/= w) : type {{[0-9]+}}
-- CHECK: m3 <= ieee.numeric_std."?<"[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.std_logic_1164.std_ulogic](u, 3) : type {{[0-9]+}}
-- CHECK: m4 <= (x ?= y) : type {{[0-9]+}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all, ieee.numeric_std.all;
entity top is
  port (a, b : in std_logic; v, w : in std_logic_vector(3 downto 0);
        u : in unsigned(3 downto 0); x, y : in bit_vector(3 downto 0));
end entity;
architecture rtl of top is
  type state is (idle, busy);
  type pair is record
    s : state;
    n : integer;
  end record;
  signal s, t : state;
  signal p, q : pair;
  signal c1, c2, c3, c4, c5 : boolean;
  signal m1, m2, m3 : std_ulogic;
  signal m4 : bit;
begin
  c1 <= s >= t;
  c2 <= p = q;
  c3 <= v /= w;
  c4 <= x < y;
  c5 <= u = 3;
  m1 <= a ?= b;
  m2 <= v ?/= w;
  m3 <= u ?< 3;
  m4 <= x ?= y;
end architecture;
