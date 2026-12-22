-- More places that require a static expression, and primaries that fall
-- short. An interface default that is not static is DT0902, a warning by
-- default (LRM 6.5.2); the value of an attribute of a design unit and of
-- 'FOREIGN is locally static (LRM 7.2);
-- the dimension of an array attribute is locally static (LRM 16.2.3), the
-- time of 'DELAYED static (LRM 16.2.4), and the generate index of an
-- external name static (LRM 8.7). An attribute of a parameter, port or
-- generic whose declared subtype is not fully constrained is only globally
-- static (LRM 9.4.2 f); a constant of a subprogram with a value that is
-- not static is not static (LRM 9.4.3, 14.6); an indexed name with an
-- index that is not static is not static (LRM 9.4.2 n).
-- A deferred constant is only globally static (LRM 9.4.2 b, 9.4.3 e). A
-- subprogram body that completes a declaration repeats its defaults, which
-- are reported at the declaration only. An impure method makes a generate
-- condition not static; the simple name of an entity is only globally
-- static (LRM 9.4.3 j).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:164..167: warning[DT0902]: the default expression of an interface object is not static, as now is an impure function: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:646..653: warning[DT0902]: the default expression of an interface object is not static, as now_val is an impure function: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:741..749: error[DT0386]: the value of this attribute specification is only globally static, as the subtype of g is not locally static: it must be locally static (LRM 7.2, 9.4.2)
-- CHECK-NEXT: t.vhd:985..993: error[DT0386]: this choice is only globally static, as the subtype of s is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1018..1019: error[DT0386]: this choice is not static, as k is a constant that is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1115..1122: warning[DT0902]: the default expression of an interface object is not static, as now_val is an impure function: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:1243..1260: error[DT0386]: the value of this attribute specification is only globally static, as g2 is a generic: it must be locally static (LRM 7.2, 9.4.2)
-- CHECK-NEXT: t.vhd:1281..1292: error[DT0386]: the condition of an if generate statement is not static, as iget is an impure function: it must be static (LRM 11.8, 9.4)
-- CHECK-NEXT: t.vhd:1548..1557: error[DT0386]: this choice is only globally static, as the subtype of pv is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1578..1586: error[DT0386]: this choice is only globally static, as the subtype of g is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1607..1614: error[DT0386]: this choice is not static, as sig is a signal: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1635..1644: error[DT0386]: this choice is only globally static, as dc is a deferred constant: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1722..1735: error[DT0386]: this choice is only globally static, as e is not an object of a locally static subtype, so e'simple_name is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1804..1818: error[DT0386]: the dimension of an array attribute is not static, as n is a variable: it must be locally static (LRM 16.2.3, 9.4.2)
-- CHECK-NEXT: t.vhd:1847..1855: error[DT0386]: the time of a signal attribute is not static, as n is a variable: it must be static (LRM 16.2.4, 9.4)
-- CHECK-NEXT: t.vhd:1890..1891: error[DT0386]: the generate index of an external name is not static, as n is a variable: it must be static (LRM 8.7, 9.4)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  impure function now_val return integer;
  constant ca : integer_vector(0 to 3) := (1, 2, 3, 4);
  constant dc : integer;
  procedure p2 (t : time := now);
  type counter is protected
    impure function iget return integer;
  end protected;
end;
package body p is
  constant dc : integer := 3;
  procedure p2 (t : time := now) is
  begin
  end;
  type counter is protected body
    impure function iget return integer is
    begin
      return 1;
    end;
  end protected body;
  impure function now_val return integer is
  begin
    return 0;
  end;
end;
use work.p.all;
entity e is
  generic (g : string := "ab"; g2 : integer := now_val);
  port (pv : in bit_vector);
  attribute a : integer;
  attribute a of e : entity is g'length;
end;
architecture a of e is
  signal sig : integer := 0;
  signal sb : bit;
  shared variable sv : counter;
  function width (s : string) return integer is
    constant k : integer := s'length;
  begin
    case s'length is
      when s'length => return 1;
      when k => return 2;
      when others => return 0;
    end case;
  end;
  procedure q (x : integer := now_val) is
  begin
  end;
  function fn return integer is
  begin
    return 0;
  end;
  attribute foreign of fn : function is integer'image(g2);
begin
  maybe : if sv.iget = 1 generate
  end generate;
  gen : for i in 0 to 1 generate
    signal s : bit;
  begin
  end generate;
  process
    variable n : integer := 0;
    variable v : bit_vector(0 to 3);
    variable str : string(1 to 1) := "e";
  begin
    case n is
      when pv'length => null;
      when g'length => null;
      when ca(sig) => null;
      when work.p.dc => null;
      when others => null;
    end case;
    case str is
      when e'simple_name => null;
      when others => null;
    end case;
    n := v'length(integer'pos(n));
    wait until sb'delayed(n * 1 ns) = '1';
    sb <= <<signal .e.gen(n).s : bit>>;
    wait;
  end process;
end;
