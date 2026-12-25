-- A package instance declared in a subprogram that belongs to a package instance
-- (li, lo), is an instance of a generic subprogram (i1 to i3) or is declared in
-- another subprogram (n1, n2) has the values that need neither a generic of
-- that instance nor a constant of the enclosing subprogram. Those of a1, b1, c1
-- and d1 do need one: each call elaborates the instance (LRM 14.6), which downto
-- does once for the block, and the read is DT0470.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   constant a1 : ?
-- CHECK-NEXT:   constant a2 : natural = 6
-- CHECK-NEXT:   constant a3 : natural = 7
-- CHECK-NEXT:   constant b1 : ?
-- CHECK-NEXT:   constant b2 : natural = 6
-- CHECK-NEXT:   constant b3 : natural = 6
-- CHECK-NEXT:   constant c1 : ?
-- CHECK-NEXT:   constant c2 : natural = 7
-- CHECK-NEXT:   constant d1 : ?
-- CHECK-NEXT:   constant d2 : natural = 6
-- CHECK-NEXT:   constant d3 : natural = 7
-- CHECK-NEXT: t.vhd:1935..1945: warning[DT0470]: k is read, but it is of a package instance declared in a subprogram, which each call elaborates (LRM 14.6): downto elaborates it once, without the parameters and variables of the call, and that gives it no value, in the call of s1 (in instance :top)
-- CHECK-NEXT: t.vhd:439..442: note: reported here
-- CHECK-NEXT: t.vhd:2052..2054: warning[DT0470]: k is read, but it is of a package instance declared in a subprogram, which each call elaborates (LRM 14.6): downto elaborates it once, without the parameters and variables of the call, and that gives it no value, in the call of gf (in instance :top)
-- CHECK-NEXT: t.vhd:974..977: note: reported here
-- CHECK-NEXT: t.vhd:2145..2147: warning[DT0470]: k is read, but it is of a package instance declared in a subprogram, which each call elaborates (LRM 14.6): downto elaborates it once, without the parameters and variables of the call, and that gives it no value, in the call of n1 (in instance :top)
-- CHECK-NEXT: t.vhd:1596..1599: note: reported here
-- CHECK-NEXT: t.vhd:2207..2212: warning[DT0470]: k is read, but it is of a package instance declared in a subprogram, which each call elaborates (LRM 14.6): downto elaborates it once, without the parameters and variables of the call, and that gives it no value, in the call of s1 (in instance :top)
-- CHECK-NEXT: t.vhd:439..442: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant k : natural := w * 2;
  constant b : natural;
end package;
package body g is
  constant b : natural := k + 1;
end package body;
package gp is
  generic (v : natural);
  function s1 return natural;
  function s2 return natural;
  function s3 return natural;
end package;
package body gp is
  function s1 return natural is
    package q is new work.g generic map (w => v);
  begin
    return q.k;
  end function;
  function s2 return natural is
    package q is new work.g generic map (w => 3);
  begin
    return q.k;
  end function;
  function s3 return natural is
    package q is new work.g generic map (w => 3);
  begin
    return q.b;
  end function;
end package body;
package li is new work.gp generic map (v => 5);
entity top is
  generic (n : natural := 3);
end entity;
architecture t of top is
  function gf generic (v : natural) return natural is
    package q is new work.g generic map (w => v);
  begin
    return q.k;
  end function;
  function gf2 generic (v : natural) return natural is
    package q is new work.g generic map (w => 3);
  begin
    return q.k;
  end function;
  function gf3 generic (v : natural) return natural is
    package q is new work.g generic map (w => n);
  begin
    return q.k;
  end function;
  function i1 is new gf generic map (v => 4);
  function i2 is new gf2 generic map (v => 4);
  function i3 is new gf3 generic map (v => 4);
  function n1 return natural is
    constant o : natural := 5;
    function i return natural is
      package q is new work.g generic map (w => o);
    begin
      return q.k;
    end function;
  begin
    return i;
  end function;
  function n2 return natural is
    function i return natural is
      package q is new work.g generic map (w => n);
    begin
      return q.b;
    end function;
  begin
    return i;
  end function;
  package lo is new work.gp generic map (v => n);
  constant a1 : natural := work.li.s1;
  constant a2 : natural := work.li.s2;
  constant a3 : natural := work.li.s3;
  constant b1 : natural := i1;
  constant b2 : natural := i2;
  constant b3 : natural := i3;
  constant c1 : natural := n1;
  constant c2 : natural := n2;
  constant d1 : natural := lo.s1;
  constant d2 : natural := lo.s2;
  constant d3 : natural := lo.s3;
begin
end architecture;
