-- 'BASE denotes a base type: a scalar base type is a locally static
-- subtype whatever the range of its prefix, and the element subtype of the
-- base type of an array type is the element subtype the array definition
-- gives, so its attributes are as static as that element subtype (LRM
-- 5.3.2.1, 9.4.2 f, 16.2.2, 16.2.3). The attributes of an element subtype
-- or of an object subtype that depends on a generic are no locally static
-- case choice (LRM 10.9).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.ba entity t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   40..41 4 : local
-- CHECK-NEXT: work.ba(a) architecture t.vhd
-- CHECK-NEXT:   subtype ip : subtype global
-- CHECK-NEXT:   103..109 0 to w : global
-- CHECK-NEXT:   103..104 0 : local
-- CHECK-NEXT:   108..109 w : global
-- CHECK-NEXT:   type ia : subtype global
-- CHECK-NEXT:   131..137 0 to 3 : local
-- CHECK-NEXT:   131..132 0 : local
-- CHECK-NEXT:   136..137 3 : local
-- CHECK-NEXT:   156..162 0 to w : global
-- CHECK-NEXT:   156..157 0 : local
-- CHECK-NEXT:   161..162 w : global
-- CHECK-NEXT:   type il : subtype local
-- CHECK-NEXT:   184..190 0 to 3 : local
-- CHECK-NEXT:   184..185 0 : local
-- CHECK-NEXT:   189..190 3 : local
-- CHECK-NEXT:   209..215 0 to 7 : local
-- CHECK-NEXT:   209..210 0 : local
-- CHECK-NEXT:   214..215 7 : local
-- CHECK-NEXT:   type lv : subtype none
-- CHECK-NEXT:   272..278 0 to 7 : local
-- CHECK-NEXT:   272..273 0 : local
-- CHECK-NEXT:   277..278 7 : local
-- CHECK-NEXT:   342..343 0 : local
-- CHECK-NEXT:   362..363 n : none
-- CHECK-NEXT:   378..390 ip'base'high : local
-- CHECK-NEXT:   411..435 il'base'element'high - 1 : local
-- CHECK-NEXT:   411..431 il'base'element'high : local
-- CHECK-NEXT:   434..435 1 : local
-- CHECK-NEXT:   456..480 lv'base'element'high - 2 : local
-- CHECK-NEXT:   456..476 lv'base'element'high : local
-- CHECK-NEXT:   479..480 2 : local
-- CHECK-NEXT:   501..525 ia'base'element'high - 3 : global
-- CHECK-NEXT:   501..521 ia'base'element'high : global
-- CHECK-NEXT:   524..525 3 : local
-- CHECK-NEXT:   546..565 si'subtype'high - 4 : global
-- CHECK-NEXT:   546..561 si'subtype'high : global
-- CHECK-NEXT:   564..565 4 : local
-- CHECK-NEXT: t.vhd:501..525: error[DT0386]: this choice is only globally static, as the subtype ia'base'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:546..565: error[DT0386]: this choice is only globally static, as the subtype si'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity ba is
  generic (w : positive := 4);
end;
architecture a of ba is
  subtype ip is integer range 0 to w;
  type ia is array (0 to 3) of integer range 0 to w;
  type il is array (0 to 3) of integer range 0 to 7;
  type lv is array (natural range <>) of integer range 0 to 7;
  signal si : ip;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when ip'base'high => null;
      when il'base'element'high - 1 => null;
      when lv'base'element'high - 2 => null;
      when ia'base'element'high - 3 => null;
      when si'subtype'high - 4 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
