-- A package instance declared in a subprogram whose actuals are static has
-- its values, also when they name constants of the architecture: f(5) = 20 +
-- 5 = 25, and f5(0) = 5 * 10 = 50 through the body of a generic package of
-- the function. Each call elaborates the instance (LRM 14.6), which downto
-- does not do: a read of what depends on the call is the warning DT0470, and
-- only what needs it is unknown. The subtype of a signal may call such a
-- function (14.4.2.1).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   constant m : natural = 5
-- CHECK-NEXT:   signal s0 : bit_vector(0 to 25)
-- CHECK-NEXT:   signal s1 : ?
-- CHECK-NEXT:   signal s2 : bit_vector(0 to 5)
-- CHECK-NEXT:   constant c0 : natural = 23
-- CHECK-NEXT:   constant c2 : ?
-- CHECK-NEXT:   constant c3 : ?
-- CHECK-NEXT:   constant c4 : natural = 10
-- CHECK-NEXT:   constant c5 : natural = 50
-- CHECK-NEXT:   constant c6 : ?
-- CHECK-NEXT: t.vhd:1599..1604: warning[DT0470]: k is read, but it is of a package instance declared in a subprogram, which each call elaborates (LRM 14.6): downto elaborates it once, without the parameters and variables of the call, and that gives it no value, in the call of f1 (in instance :top)
-- CHECK-NEXT: t.vhd:705..708: note: reported here
-- CHECK-NEXT: t.vhd:1701..1706: warning[DT0470]: st is read, but it is of a package instance declared in a subprogram, which each call elaborates (LRM 14.6): downto elaborates it once, without the parameters and variables of the call, and that gives it no value, in the call of f2 (in instance :top)
-- CHECK-NEXT: t.vhd:840..844: note: reported here
-- CHECK-NEXT: t.vhd:1735..1740: warning[DT0470]: k is read, but it is of a package instance declared in a subprogram, which each call elaborates (LRM 14.6): downto elaborates it once, without the parameters and variables of the call, and that gives it no value, in the call of f3 (in instance :top)
-- CHECK-NEXT: t.vhd:248..249: note: reported here
-- CHECK-NEXT: t.vhd:1837..1842: warning[DT0470]: p is read, but it is of a package instance declared in a subprogram, which each call elaborates (LRM 14.6): downto elaborates it once, without the parameters and variables of the call, and that gives it no value, in the call of f5 (in instance :top)
-- CHECK-NEXT: t.vhd:1511..1514: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant k : natural := w * 2;
  constant l : natural := 7;
  subtype st is bit_vector(1 to k);
  function gf return natural;
end package;
package body g is
  function gf return natural is
  begin
    return k + 1;
  end function;
end package body;
entity top is
  generic (n : natural := 3);
end entity;
architecture a of top is
  constant m : natural := 5;
  function f(x : natural) return natural is
    package q is new work.g generic map (w => m);
    package q2 is new work.g generic map (w => q.k);
  begin
    return q2.k + x;
  end function;
  function f1(x : natural) return natural is
    package q is new work.g generic map (w => x);
  begin
    return q.k;
  end function;
  function f2(x : natural) return natural is
    package q is new work.g generic map (w => x);
  begin
    return q.st'length;
  end function;
  function f3(x : natural) return natural is
    package q is new work.g generic map (w => x);
  begin
    return q.gf;
  end function;
  function f4(x : natural) return natural is
    package q is new work.g generic map (w => x);
  begin
    return q.l + x;
  end function;
  function f5(x : natural) return natural is
    package l is
      generic (w : natural);
      constant k : natural;
      constant p : natural := w + x;
    end package;
    package body l is
      constant k : natural := w * 10;
    end package body;
    package q is new l generic map (w => m);
  begin
    if x = 0 then
      return q.k;
    end if;
    return q.p;
  end function;
  signal s0 : bit_vector(0 to f(m));
  signal s1 : bit_vector(0 to f1(m));
  signal s2 : bit_vector(0 to m);
  constant c0 : natural := f(n);
  constant c2 : natural := f2(n);
  constant c3 : natural := f3(n);
  constant c4 : natural := f4(n);
  constant c5 : natural := f5(0);
  constant c6 : natural := f5(n);
begin
end architecture;
