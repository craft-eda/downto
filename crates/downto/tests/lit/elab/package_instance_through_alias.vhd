-- An alias of an uninstantiated package denotes that package (LRM 6.6.3), so
-- the generic map of an instance made through the alias names the generics of
-- the package (LRM 4.9, 6.5.7.1): 7 + 5 * k with the k of the map, by name or
-- by position, and with the default 9 only without a map. The place of the
-- instance does not matter: a function, a procedure, a process, a package or
-- an architecture; nor does an alias of the alias, or one of a package that an
-- instance holds.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant in_function : integer = 17
-- CHECK-NEXT:   constant by_position : integer = 37
-- CHECK-NEXT:   constant in_architecture : integer = 22
-- CHECK-NEXT:   constant by_default : integer = 52
-- CHECK-NEXT:   constant of_alias : integer = 27
-- CHECK-NEXT:   constant in_package : integer = 32
-- CHECK-NEXT:   constant of_held : integer = 142
-- CHECK-NEXT:   signal s : integer
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     constant in_process : integer = 47
-- CHECK-NEXT:     constant in_procedure : integer = 42
-- CHECK-NEXT:     drives s
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g1 is
  generic (k : integer := 9);
  constant c : integer := 7 + 5 * k;
end package;
package g2 is
  generic (z : integer := 0);
  alias a is work.g1;
  alias b is a;
  package h is
    generic (k : integer := 9);
    constant c : integer := 7 + 5 * k + 100 * z;
  end package;
  alias ah is h;
end package;
package g3 is
  alias l is work.g1;
  package i is new l generic map (k => 5);
end package;
entity top is
end entity;
architecture rtl of top is
  package y is new work.g2 generic map (z => 1);
  function fn return integer is
    package x is new y.a generic map (k => 2);
  begin
    return x.c;
  end function;
  function fp return integer is
    package x is new y.a generic map (6);
  begin
    return x.c;
  end function;
  procedure pr (r : out integer) is
    package x is new y.b generic map (k => 7);
  begin
    r := x.c;
  end procedure;
  impure function call return integer is
    variable r : integer;
  begin
    pr(r);
    return r;
  end function;
  package ya is new y.a generic map (k => 3);
  package yd is new y.a;
  package yb is new y.b generic map (k => 4);
  package yh is new y.ah generic map (k => 7);
  constant in_function : integer := fn;
  constant by_position : integer := fp;
  constant in_architecture : integer := ya.c;
  constant by_default : integer := yd.c;
  constant of_alias : integer := yb.c;
  constant in_package : integer := work.g3.i.c;
  constant of_held : integer := yh.c;
  signal s : integer;
begin
  p : process
    package x is new y.a generic map (k => 8);
    constant in_process : integer := x.c;
    constant in_procedure : integer := call;
  begin
    s <= in_process;
    wait;
  end process;
end architecture;
