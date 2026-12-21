-- Calls of declared functions and procedures are interpreted (LRM 4.2,
-- 10): while, for and plain loops with next and exit, if and case
-- statements, local variables and subtypes, recursion, procedures with out
-- parameters, nested subprograms, parameter defaults and named
-- association, element and record element assignment, a declared
-- operator, a function of a package declared in an architecture, and
-- functions of IEEE.NUMERIC_STD, whose bodies are
-- interpreted as written. A call's result is globally static. NVC 1.23.1
-- and GHDL 6.1.0 give the same values, except for `np`, which GHDL gives
-- as 4 and NVC fails to elaborate with an internal error.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.c package t.vhd
-- CHECK-NEXT:   constant work.c.log_1024 = 10
-- CHECK-NEXT:   constant work.c.log_1000 = 10
-- CHECK-NEXT:   constant work.c.fact_10 = 3628800
-- CHECK-NEXT:   constant work.c.rev = "00001011" (7 downto 0)
-- CHECK-NEXT:   constant work.c.count = 3
-- CHECK-NEXT:   constant work.c.g = 'B'
-- CHECK-NEXT:   constant work.c.s1 = 55
-- CHECK-NEXT:   constant work.c.s2 = 30
-- CHECK-NEXT:   constant work.c.p = (x => 11, y => 22)
-- CHECK-NEXT:   constant work.c.q = (x => 22, y => 11)
-- CHECK-NEXT:   constant work.c.w = "1111" (3 downto 0)
-- CHECK-NEXT:   constant work.c.h = 503
-- CHECK-NEXT:   constant work.c.fset = 2
-- CHECK-NEXT:   constant work.c.u = "11001000" (7 downto 0)
-- CHECK-NEXT:   constant work.c.sz = "000011001000" (11 downto 0)
-- CHECK-NEXT:   constant work.c.n = 201
-- CHECK-NEXT:   constant work.c.sl = "1101" (3 downto 0)
-- CHECK-NEXT: work.f package t.vhd
-- CHECK-NEXT: work.f package body t.vhd
-- CHECK-NEXT:   subtype work.f(body).filled.word : deferred (subprogram)
-- CHECK-NEXT: work.np entity t.vhd
-- CHECK-NEXT: work.np(a) architecture t.vhd
-- CHECK-NEXT:   constant work.np(a).k = 4
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
package f is
  function clog2(n : positive) return natural;
  function fact(n : natural) return positive;
  function reverse(v : bit_vector) return bit_vector;
  function ones(v : bit_vector) return natural;
  function grade(n : integer) return character;
  function sum_to(n : natural; step : positive := 1) return natural;
  type pair is record
    x, y : integer;
  end record;
  function "+"(a, b : pair) return pair;
  function swap(p : pair) return pair;
  function filled(b : bit) return bit_vector;
  procedure split(n : in natural; hi, lo : out natural);
  function halves(n : natural) return natural;
  function first_set(v : bit_vector) return integer;
end package;
package body f is
  function clog2(n : positive) return natural is
    variable r : natural := 0;
    variable p : positive := 1;
  begin
    while p < n loop
      p := p * 2;
      r := r + 1;
    end loop;
    return r;
  end function;
  function fact(n : natural) return positive is
  begin
    if n <= 1 then
      return 1;
    end if;
    return n * fact(n - 1);
  end function;
  function reverse(v : bit_vector) return bit_vector is
    variable r : bit_vector(v'range);
  begin
    for i in v'range loop
      r(i) := v(v'left + v'right - i);
    end loop;
    return r;
  end function;
  function ones(v : bit_vector) return natural is
    variable n : natural := 0;
  begin
    for i in v'range loop
      next when v(i) = '0';
      n := n + 1;
    end loop;
    return n;
  end function;
  function grade(n : integer) return character is
  begin
    case n is
      when 90 to 100 => return 'A';
      when 80 to 89 => return 'B';
      when others => return 'C';
    end case;
  end function;
  function sum_to(n : natural; step : positive := 1) return natural is
    variable s : natural := 0;
    variable i : natural := 0;
  begin
    loop
      exit when i > n;
      s := s + i;
      i := i + step;
    end loop;
    return s;
  end function;
  function "+"(a, b : pair) return pair is
  begin
    return (a.x + b.x, a.y + b.y);
  end function;
  function swap(p : pair) return pair is
    variable r : pair := p;
  begin
    r.x := p.y;
    r.y := p.x;
    return r;
  end function;
  function filled(b : bit) return bit_vector is
    subtype word is bit_vector(3 downto 0);
  begin
    return word'(others => b);
  end function;
  procedure split(n : in natural; hi, lo : out natural) is
  begin
    hi := n / 16;
    lo := n mod 16;
  end procedure;
  function halves(n : natural) return natural is
    variable h, l : natural;
  begin
    split(n, h, l);
    return h * 100 + l;
  end function;
  function first_set(v : bit_vector) return integer is
    function at(i : integer) return boolean is
    begin
      return v(i) = '1';
    end function;
  begin
    for i in v'range loop
      if at(i) then
        return i;
      end if;
    end loop;
    return -1;
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.f.all;
package c is
  constant log_1024 : natural := clog2(1024);
  constant log_1000 : natural := clog2(1000);
  constant fact_10 : positive := fact(10);
  constant rev : bit_vector(7 downto 0) := reverse("11010000");
  constant count : natural := ones("1011");
  constant g : character := grade(85);
  constant s1 : natural := sum_to(10);
  constant s2 : natural := sum_to(step => 2, n => 10);
  constant p : pair := (1, 2) + (10, 20);
  constant q : pair := swap(p);
  constant w : bit_vector(3 downto 0) := filled('1');
  constant h : natural := halves(16#53#);
  constant fset : integer := first_set("0010");
  constant u : unsigned(7 downto 0) := to_unsigned(200, 8);
  constant sz : unsigned(11 downto 0) := resize(u, 12);
  constant n : natural := to_integer(u) + 1;
  constant sl : std_logic_vector(3 downto 0) := std_logic_vector(to_signed(-3, 4));
end package;
entity np is end entity;
architecture a of np is
  package lm is
    function w(n : positive) return positive;
  end package lm;
  package body lm is
    function w(n : positive) return positive is
    begin
      return n + 1;
    end function;
  end package body lm;
  constant k : positive := lm.w(3);
begin
end architecture;
