-- More places that require a static expression, and primaries that fall
-- short. An interface default is static (LRM 6.5.2); the value of an
-- attribute of a design unit and of 'FOREIGN is locally static (LRM 7.2);
-- the dimension of an array attribute is locally static (LRM 16.2.3), the
-- time of 'DELAYED static (LRM 16.2.4), and the generate index of an
-- external name static (LRM 8.7). An attribute of a parameter, port or
-- generic whose declared subtype is not fully constrained is only globally
-- static (LRM 9.4.2 f); a constant of a subprogram with a value that is
-- not static is not static (LRM 9.4.3, 14.6); an indexed name with an
-- index that is not static is not static (LRM 9.4.2 n).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:287..294: error[DT0386]: the default expression of an interface object is not static, as now_val is an impure function: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:382..390: error[DT0386]: the value of this attribute specification is only globally static, as the subtype of g is not locally static: it must be locally static (LRM 7.2, 9.4.2)
-- CHECK-NEXT: t.vhd:594..602: error[DT0386]: this choice is only globally static, as the subtype of s is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:627..628: error[DT0386]: this choice is not static, as k is a constant that is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:724..731: error[DT0386]: the default expression of an interface object is not static, as now_val is an impure function: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:852..869: error[DT0386]: the value of this attribute specification is only globally static, as g2 is a generic: it must be locally static (LRM 7.2, 9.4.2)
-- CHECK-NEXT: t.vhd:1065..1074: error[DT0386]: this choice is only globally static, as the subtype of pv is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1095..1103: error[DT0386]: this choice is only globally static, as the subtype of g is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1124..1131: error[DT0386]: this choice is not static, as sig is a signal: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1200..1214: error[DT0386]: the dimension of an array attribute is not static, as n is a variable: it must be locally static (LRM 16.2.3, 9.4.2)
-- CHECK-NEXT: t.vhd:1243..1251: error[DT0386]: the time of a signal attribute is not static, as n is a variable: it must be static (LRM 16.2.4, 9.4)
-- CHECK-NEXT: t.vhd:1286..1287: error[DT0386]: the generate index of an external name is not static, as n is a variable: it must be static (LRM 8.7, 9.4)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  impure function now_val return integer;
  constant ca : integer_vector(0 to 3) := (1, 2, 3, 4);
end;
package body p is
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
  gen : for i in 0 to 1 generate
    signal s : bit;
  begin
  end generate;
  process
    variable n : integer := 0;
    variable v : bit_vector(0 to 3);
  begin
    case n is
      when pv'length => null;
      when g'length => null;
      when ca(sig) => null;
      when others => null;
    end case;
    n := v'length(integer'pos(n));
    wait until sb'delayed(n * 1 ns) = '1';
    sb <= <<signal .e.gen(n).s : bit>>;
    wait;
  end process;
end;
