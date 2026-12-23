-- 'ELEMENT of a subtype or signal whose array constraint constrains the
-- element subtypes below the first level denotes the element subtype that
-- constraint gives, at every depth (LRM 5.3.2.2, 16.2.3): its 'LENGTH is
-- locally static when that element constraint is (xl, xo, yl, zl, sl),
-- whatever the outer index ranges, and globally static when it depends on
-- a generic (xg, yg, zg, sg), so it is reported as a case choice (LRM
-- 9.4.2 f, 9.4.3, 10.9).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.nc entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   39..40 3 : local
-- CHECK-NEXT: work.nc(a) architecture t.vhd
-- CHECK-NEXT:   type u2 : subtype none
-- CHECK-NEXT:   type u3 : subtype none
-- CHECK-NEXT:   type u4 : subtype none
-- CHECK-NEXT:   subtype xl : subtype local
-- CHECK-NEXT:   234..240 0 to 0 : local
-- CHECK-NEXT:   234..235 0 : local
-- CHECK-NEXT:   239..240 0 : local
-- CHECK-NEXT:   242..248 0 to 0 : local
-- CHECK-NEXT:   242..243 0 : local
-- CHECK-NEXT:   247..248 0 : local
-- CHECK-NEXT:   250..260 3 downto 0 : local
-- CHECK-NEXT:   250..251 3 : local
-- CHECK-NEXT:   259..260 0 : local
-- CHECK-NEXT:   subtype xg : subtype global
-- CHECK-NEXT:   282..288 0 to 0 : local
-- CHECK-NEXT:   282..283 0 : local
-- CHECK-NEXT:   287..288 0 : local
-- CHECK-NEXT:   290..296 0 to 0 : local
-- CHECK-NEXT:   290..291 0 : local
-- CHECK-NEXT:   295..296 0 : local
-- CHECK-NEXT:   298..308 g downto 0 : global
-- CHECK-NEXT:   298..299 g : global
-- CHECK-NEXT:   307..308 0 : local
-- CHECK-NEXT:   subtype xo : subtype global
-- CHECK-NEXT:   330..336 0 to g : global
-- CHECK-NEXT:   330..331 0 : local
-- CHECK-NEXT:   335..336 g : global
-- CHECK-NEXT:   338..344 0 to g : global
-- CHECK-NEXT:   338..339 0 : local
-- CHECK-NEXT:   343..344 g : global
-- CHECK-NEXT:   346..356 3 downto 0 : local
-- CHECK-NEXT:   346..347 3 : local
-- CHECK-NEXT:   355..356 0 : local
-- CHECK-NEXT:   subtype yl : subtype local
-- CHECK-NEXT:   378..384 0 to 0 : local
-- CHECK-NEXT:   378..379 0 : local
-- CHECK-NEXT:   383..384 0 : local
-- CHECK-NEXT:   386..392 0 to 0 : local
-- CHECK-NEXT:   386..387 0 : local
-- CHECK-NEXT:   391..392 0 : local
-- CHECK-NEXT:   394..400 0 to 0 : local
-- CHECK-NEXT:   394..395 0 : local
-- CHECK-NEXT:   399..400 0 : local
-- CHECK-NEXT:   402..412 3 downto 0 : local
-- CHECK-NEXT:   402..403 3 : local
-- CHECK-NEXT:   411..412 0 : local
-- CHECK-NEXT:   subtype yg : subtype global
-- CHECK-NEXT:   434..440 0 to 0 : local
-- CHECK-NEXT:   434..435 0 : local
-- CHECK-NEXT:   439..440 0 : local
-- CHECK-NEXT:   442..448 0 to 0 : local
-- CHECK-NEXT:   442..443 0 : local
-- CHECK-NEXT:   447..448 0 : local
-- CHECK-NEXT:   450..456 0 to 0 : local
-- CHECK-NEXT:   450..451 0 : local
-- CHECK-NEXT:   455..456 0 : local
-- CHECK-NEXT:   458..468 g downto 0 : global
-- CHECK-NEXT:   458..459 g : global
-- CHECK-NEXT:   467..468 0 : local
-- CHECK-NEXT:   subtype zl : subtype local
-- CHECK-NEXT:   subtype zg : subtype global
-- CHECK-NEXT:   510..516 0 to 0 : local
-- CHECK-NEXT:   510..511 0 : local
-- CHECK-NEXT:   515..516 0 : local
-- CHECK-NEXT:   518..528 g downto 0 : global
-- CHECK-NEXT:   518..519 g : global
-- CHECK-NEXT:   527..528 0 : local
-- CHECK-NEXT:   548..554 0 to 0 : local
-- CHECK-NEXT:   548..549 0 : local
-- CHECK-NEXT:   553..554 0 : local
-- CHECK-NEXT:   556..562 0 to 0 : local
-- CHECK-NEXT:   556..557 0 : local
-- CHECK-NEXT:   561..562 0 : local
-- CHECK-NEXT:   564..574 3 downto 0 : local
-- CHECK-NEXT:   564..565 3 : local
-- CHECK-NEXT:   573..574 0 : local
-- CHECK-NEXT:   594..600 0 to 0 : local
-- CHECK-NEXT:   594..595 0 : local
-- CHECK-NEXT:   599..600 0 : local
-- CHECK-NEXT:   602..608 0 to 0 : local
-- CHECK-NEXT:   602..603 0 : local
-- CHECK-NEXT:   607..608 0 : local
-- CHECK-NEXT:   610..620 g downto 0 : global
-- CHECK-NEXT:   610..611 g : global
-- CHECK-NEXT:   619..620 0 : local
-- CHECK-NEXT:   667..668 0 : local
-- CHECK-NEXT:   687..688 n : none
-- CHECK-NEXT:   703..728 xl'element'element'length : local
-- CHECK-NEXT:   749..779 xg'element'element'length + 10 : global
-- CHECK-NEXT:   749..774 xg'element'element'length : global
-- CHECK-NEXT:   777..779 10 : local
-- CHECK-NEXT:   800..830 xo'element'element'length + 20 : local
-- CHECK-NEXT:   800..825 xo'element'element'length : local
-- CHECK-NEXT:   828..830 20 : local
-- CHECK-NEXT:   851..889 yl'element'element'element'length + 30 : local
-- CHECK-NEXT:   851..884 yl'element'element'element'length : local
-- CHECK-NEXT:   887..889 30 : local
-- CHECK-NEXT:   910..948 yg'element'element'element'length + 40 : global
-- CHECK-NEXT:   910..943 yg'element'element'element'length : global
-- CHECK-NEXT:   946..948 40 : local
-- CHECK-NEXT:   969..999 zl'element'element'length + 50 : local
-- CHECK-NEXT:   969..994 zl'element'element'length : local
-- CHECK-NEXT:   997..999 50 : local
-- CHECK-NEXT:   1020..1042 zg'element'length + 60 : global
-- CHECK-NEXT:   1020..1037 zg'element'length : global
-- CHECK-NEXT:   1040..1042 60 : local
-- CHECK-NEXT:   1063..1093 sl'element'element'length + 70 : local
-- CHECK-NEXT:   1063..1088 sl'element'element'length : local
-- CHECK-NEXT:   1091..1093 70 : local
-- CHECK-NEXT:   1114..1144 sg'element'element'length + 80 : global
-- CHECK-NEXT:   1114..1139 sg'element'element'length : global
-- CHECK-NEXT:   1142..1144 80 : local
-- CHECK-NEXT: t.vhd:749..779: error[DT0386]: this choice is only globally static, as the subtype xg'element'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:910..948: error[DT0386]: this choice is only globally static, as the subtype yg'element'element'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1020..1042: error[DT0386]: this choice is only globally static, as the subtype zg'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1114..1144: error[DT0386]: this choice is only globally static, as the subtype sg'element'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity nc is
  generic (g : natural := 3);
end;
architecture a of nc is
  type u2 is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of u2;
  type u4 is array (natural range <>) of u3;
  subtype xl is u3(0 to 0)(0 to 0)(3 downto 0);
  subtype xg is u3(0 to 0)(0 to 0)(g downto 0);
  subtype xo is u3(0 to g)(0 to g)(3 downto 0);
  subtype yl is u4(0 to 0)(0 to 0)(0 to 0)(3 downto 0);
  subtype yg is u4(0 to 0)(0 to 0)(0 to 0)(g downto 0);
  subtype zl is xl;
  subtype zg is u2(0 to 0)(g downto 0);
  signal sl : u3(0 to 0)(0 to 0)(3 downto 0);
  signal sg : u3(0 to 0)(0 to 0)(g downto 0);
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when xl'element'element'length => null;
      when xg'element'element'length + 10 => null;
      when xo'element'element'length + 20 => null;
      when yl'element'element'element'length + 30 => null;
      when yg'element'element'element'length + 40 => null;
      when zl'element'element'length + 50 => null;
      when zg'element'length + 60 => null;
      when sl'element'element'length + 70 => null;
      when sg'element'element'length + 80 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
