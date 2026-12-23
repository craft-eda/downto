-- Each form of name an alias can denote has its subtype by its own rule,
-- per level of element subtypes, and a form that is not followed is
-- unknown and reports nothing (LRM 5.3.3, 6.6.2, 8.3 to 8.5, 9.4.2,
-- 9.4.3, 10.9, 16.2.3):
-- a slice has the range of its discrete range and the element subtypes of
-- its prefix, so a2, a slice of a constant whose index range depends on a
-- generic, is locally static, and as1, whose range does, is not; an
-- indexed name has the element subtype of its prefix (ai, aee); a slice of
-- a slice too (ass); a record element not fully constrained by its
-- declaration has the element constraint of the record constraint (a4,
-- whose index range depends on a generic and whose element does not), or
-- of a locally static record object (ar); an alias of an alias has its
-- subtype (aa); an alias of a port whose subtype is not fully constrained
-- is globally static, as the port is (ap, p); an alias of an attribute
-- name, a dereference or an external name is not followed (at, ad, ax).
-- A slice, indexed name or record element as an attribute prefix is not
-- followed either.
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.fm entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   39..40 3 : local
-- CHECK-NEXT: work.fm(a) architecture t.vhd
-- CHECK-NEXT:   type uu : subtype none
-- CHECK-NEXT:   type u3 : subtype none
-- CHECK-NEXT:   type recu : subtype none
-- CHECK-NEXT:   type bv_ptr : subtype local
-- CHECK-NEXT:   303..309 0 to g : global
-- CHECK-NEXT:   303..304 0 : local
-- CHECK-NEXT:   308..309 g : global
-- CHECK-NEXT:   311..321 3 downto 0 : local
-- CHECK-NEXT:   311..312 3 : local
-- CHECK-NEXT:   320..321 0 : local
-- CHECK-NEXT:   constant cr : local subtype local
-- CHECK-NEXT:   349..367 (f => (0 => x"0")) : local
-- CHECK-NEXT:   355..366 (0 => x"0") : local
-- CHECK-NEXT:   356..357 0 : local
-- CHECK-NEXT:   361..365 x"0" : local
-- CHECK-NEXT:   constant cg : global subtype global
-- CHECK-NEXT:   388..394 0 to g : global
-- CHECK-NEXT:   388..389 0 : local
-- CHECK-NEXT:   393..394 g : global
-- CHECK-NEXT:   396..406 3 downto 0 : local
-- CHECK-NEXT:   396..397 3 : local
-- CHECK-NEXT:   405..406 0 : local
-- CHECK-NEXT:   411..427 (others => x"0") : local
-- CHECK-NEXT:   422..426 x"0" : local
-- CHECK-NEXT:   constant cd : global subtype global
-- CHECK-NEXT:   448..454 0 to g : global
-- CHECK-NEXT:   448..449 0 : local
-- CHECK-NEXT:   453..454 g : global
-- CHECK-NEXT:   456..462 0 to 1 : local
-- CHECK-NEXT:   456..457 0 : local
-- CHECK-NEXT:   461..462 1 : local
-- CHECK-NEXT:   464..474 3 downto 0 : local
-- CHECK-NEXT:   464..465 3 : local
-- CHECK-NEXT:   473..474 0 : local
-- CHECK-NEXT:   479..507 (others => (others => x"0")) : local
-- CHECK-NEXT:   490..506 (others => x"0") : local
-- CHECK-NEXT:   501..505 x"0" : local
-- CHECK-NEXT:   constant cl8 : local subtype local
-- CHECK-NEXT:   537..547 7 downto 0 : local
-- CHECK-NEXT:   537..538 7 : local
-- CHECK-NEXT:   546..547 0 : local
-- CHECK-NEXT:   552..557 x"00" : local
-- CHECK-NEXT:   584..594 3 downto 0 : local
-- CHECK-NEXT:   584..585 3 : local
-- CHECK-NEXT:   593..594 0 : local
-- CHECK-NEXT:   alias a2 : global subtype local
-- CHECK-NEXT:   616..626 cg(0 to 1) : global
-- CHECK-NEXT:   616..618 cg : global
-- CHECK-NEXT:   619..625 0 to 1 : local
-- CHECK-NEXT:   619..620 0 : local
-- CHECK-NEXT:   624..625 1 : local
-- CHECK-NEXT:   alias a4 : none subtype global
-- CHECK-NEXT:   647..651 sr.f : none
-- CHECK-NEXT:   647..649 sr : none
-- CHECK-NEXT:   alias as1 : global subtype global
-- CHECK-NEXT:   681..696 cl8(g downto 0) : global
-- CHECK-NEXT:   681..684 cl8 : local
-- CHECK-NEXT:   685..695 g downto 0 : global
-- CHECK-NEXT:   685..686 g : global
-- CHECK-NEXT:   694..695 0 : local
-- CHECK-NEXT:   alias ai : global subtype local
-- CHECK-NEXT:   725..730 cg(1) : global
-- CHECK-NEXT:   725..727 cg : global
-- CHECK-NEXT:   728..729 1 : local
-- CHECK-NEXT:   alias aee : global subtype local
-- CHECK-NEXT:   760..768 cd(0)(1) : global
-- CHECK-NEXT:   760..765 cd(0) : global
-- CHECK-NEXT:   760..762 cd : global
-- CHECK-NEXT:   763..764 0 : local
-- CHECK-NEXT:   766..767 1 : local
-- CHECK-NEXT:   alias ass : global subtype local
-- CHECK-NEXT:   790..808 cg(0 to 2)(0 to 1) : global
-- CHECK-NEXT:   790..800 cg(0 to 2) : global
-- CHECK-NEXT:   790..792 cg : global
-- CHECK-NEXT:   793..799 0 to 2 : local
-- CHECK-NEXT:   793..794 0 : local
-- CHECK-NEXT:   798..799 2 : local
-- CHECK-NEXT:   801..807 0 to 1 : local
-- CHECK-NEXT:   801..802 0 : local
-- CHECK-NEXT:   806..807 1 : local
-- CHECK-NEXT:   alias ar : local subtype local
-- CHECK-NEXT:   829..833 cr.f : local
-- CHECK-NEXT:   829..831 cr : local
-- CHECK-NEXT:   alias ap : none subtype unknown
-- CHECK-NEXT:   862..863 p : none
-- CHECK-NEXT:   alias aa : global subtype local
-- CHECK-NEXT:   879..881 a2 : global
-- CHECK-NEXT:   alias at : none subtype unknown
-- CHECK-NEXT:   897..907 sv'delayed : none
-- CHECK-NEXT:   897..899 sv : none
-- CHECK-NEXT:   alias ax : unknown subtype unknown
-- CHECK-NEXT:   923..966 <<constant .fm.k : bit_vector(3 downto 0)>> : unknown
-- CHECK-NEXT:   1012..1013 0 : local
-- CHECK-NEXT:   alias ad : none subtype unknown
-- CHECK-NEXT:   1070..1076 pv.all : none
-- CHECK-NEXT:   1070..1072 pv : none
-- CHECK-NEXT:   1095..1096 n : none
-- CHECK-NEXT:   1111..1133 a2'subtype'length + 10 : local
-- CHECK-NEXT:   1111..1128 a2'subtype'length : local
-- CHECK-NEXT:   1131..1133 10 : local
-- CHECK-NEXT:   1154..1168 a2'length + 11 : local
-- CHECK-NEXT:   1154..1163 a2'length : local
-- CHECK-NEXT:   1154..1156 a2 : global
-- CHECK-NEXT:   1166..1168 11 : local
-- CHECK-NEXT:   1189..1211 a2'element'length + 12 : local
-- CHECK-NEXT:   1189..1206 a2'element'length : local
-- CHECK-NEXT:   1209..1211 12 : local
-- CHECK-NEXT:   1232..1254 a4'element'length + 20 : local
-- CHECK-NEXT:   1232..1249 a4'element'length : local
-- CHECK-NEXT:   1252..1254 20 : local
-- CHECK-NEXT:   1275..1289 a4'length + 21 : global
-- CHECK-NEXT:   1275..1284 a4'length : global
-- CHECK-NEXT:   1275..1277 a4 : none
-- CHECK-NEXT:   1287..1289 21 : local
-- CHECK-NEXT:   1310..1325 as1'length + 30 : global
-- CHECK-NEXT:   1310..1320 as1'length : global
-- CHECK-NEXT:   1310..1313 as1 : global
-- CHECK-NEXT:   1323..1325 30 : local
-- CHECK-NEXT:   1346..1360 ai'length + 40 : local
-- CHECK-NEXT:   1346..1355 ai'length : local
-- CHECK-NEXT:   1346..1348 ai : global
-- CHECK-NEXT:   1358..1360 40 : local
-- CHECK-NEXT:   1381..1396 aee'length + 50 : local
-- CHECK-NEXT:   1381..1391 aee'length : local
-- CHECK-NEXT:   1381..1384 aee : global
-- CHECK-NEXT:   1394..1396 50 : local
-- CHECK-NEXT:   1417..1432 ass'length + 60 : local
-- CHECK-NEXT:   1417..1427 ass'length : local
-- CHECK-NEXT:   1417..1420 ass : global
-- CHECK-NEXT:   1430..1432 60 : local
-- CHECK-NEXT:   1453..1476 ass'element'length + 61 : local
-- CHECK-NEXT:   1453..1471 ass'element'length : local
-- CHECK-NEXT:   1474..1476 61 : local
-- CHECK-NEXT:   1497..1519 ar'element'length + 70 : local
-- CHECK-NEXT:   1497..1514 ar'element'length : local
-- CHECK-NEXT:   1517..1519 70 : local
-- CHECK-NEXT:   1540..1554 ap'length + 80 : global
-- CHECK-NEXT:   1540..1549 ap'length : global
-- CHECK-NEXT:   1540..1542 ap : none
-- CHECK-NEXT:   1552..1554 80 : local
-- CHECK-NEXT:   1575..1588 p'length + 81 : global
-- CHECK-NEXT:   1575..1583 p'length : global
-- CHECK-NEXT:   1575..1576 p : none
-- CHECK-NEXT:   1586..1588 81 : local
-- CHECK-NEXT:   1609..1623 aa'length + 90 : local
-- CHECK-NEXT:   1609..1618 aa'length : local
-- CHECK-NEXT:   1609..1611 aa : global
-- CHECK-NEXT:   1621..1623 90 : local
-- CHECK-NEXT:   1644..1659 at'length + 100 : unknown
-- CHECK-NEXT:   1644..1653 at'length : unknown
-- CHECK-NEXT:   1644..1646 at : none
-- CHECK-NEXT:   1656..1659 100 : local
-- CHECK-NEXT:   1680..1695 ad'length + 110 : unknown
-- CHECK-NEXT:   1680..1689 ad'length : unknown
-- CHECK-NEXT:   1680..1682 ad : none
-- CHECK-NEXT:   1692..1695 110 : local
-- CHECK-NEXT:   1716..1731 ax'length + 111 : unknown
-- CHECK-NEXT:   1716..1725 ax'length : unknown
-- CHECK-NEXT:   1716..1718 ax : unknown
-- CHECK-NEXT:   1728..1731 111 : local
-- CHECK-NEXT:   1752..1775 cg(0 to 1)'length + 120 : unknown
-- CHECK-NEXT:   1752..1769 cg(0 to 1)'length : unknown
-- CHECK-NEXT:   1752..1762 cg(0 to 1) : global
-- CHECK-NEXT:   1752..1754 cg : global
-- CHECK-NEXT:   1755..1761 0 to 1 : local
-- CHECK-NEXT:   1755..1756 0 : local
-- CHECK-NEXT:   1760..1761 1 : local
-- CHECK-NEXT:   1772..1775 120 : local
-- CHECK-NEXT:   1796..1814 cg(1)'length + 121 : unknown
-- CHECK-NEXT:   1796..1808 cg(1)'length : unknown
-- CHECK-NEXT:   1796..1801 cg(1) : global
-- CHECK-NEXT:   1796..1798 cg : global
-- CHECK-NEXT:   1799..1800 1 : local
-- CHECK-NEXT:   1811..1814 121 : local
-- CHECK-NEXT:   1835..1852 sr.f'length + 122 : unknown
-- CHECK-NEXT:   1835..1846 sr.f'length : unknown
-- CHECK-NEXT:   1835..1839 sr.f : none
-- CHECK-NEXT:   1835..1837 sr : none
-- CHECK-NEXT:   1849..1852 122 : local
-- CHECK-NEXT: t.vhd:1275..1289: error[DT0386]: this choice is only globally static, as the subtype of a4 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1310..1325: error[DT0386]: this choice is only globally static, as the subtype of as1 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1540..1554: error[DT0386]: this choice is only globally static, as the subtype of ap is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1575..1588: error[DT0386]: this choice is only globally static, as the subtype of p is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity fm is
  generic (g : natural := 3);
  port (p : in bit_vector);
end;
architecture a of fm is
  type uu is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of uu;
  type recu is record
    f : uu;
  end record;
  type bv_ptr is access bit_vector;
  signal sr : recu(f(0 to g)(3 downto 0));
  constant cr : recu := (f => (0 => x"0"));
  constant cg : uu(0 to g)(3 downto 0) := (others => x"0");
  constant cd : u3(0 to g)(0 to 1)(3 downto 0) := (others => (others => x"0"));
  constant cl8 : bit_vector(7 downto 0) := x"00";
  signal sv : bit_vector(3 downto 0);
  alias a2 : uu is cg(0 to 1);
  alias a4 : uu is sr.f;
  alias as1 : bit_vector is cl8(g downto 0);
  alias ai : bit_vector is cg(1);
  alias aee : bit_vector is cd(0)(1);
  alias ass : uu is cg(0 to 2)(0 to 1);
  alias ar : uu is cr.f;
  alias ap : bit_vector is p;
  alias aa is a2;
  alias at is sv'delayed;
  alias ax is <<constant .fm.k : bit_vector(3 downto 0)>>;
begin
  process
    variable n : integer := 0;
    variable pv : bv_ptr;
    alias ad : bit_vector is pv.all;
  begin
    case n is
      when a2'subtype'length + 10 => null;
      when a2'length + 11 => null;
      when a2'element'length + 12 => null;
      when a4'element'length + 20 => null;
      when a4'length + 21 => null;
      when as1'length + 30 => null;
      when ai'length + 40 => null;
      when aee'length + 50 => null;
      when ass'length + 60 => null;
      when ass'element'length + 61 => null;
      when ar'element'length + 70 => null;
      when ap'length + 80 => null;
      when p'length + 81 => null;
      when aa'length + 90 => null;
      when at'length + 100 => null;
      when ad'length + 110 => null;
      when ax'length + 111 => null;
      when cg(0 to 1)'length + 120 => null;
      when cg(1)'length + 121 => null;
      when sr.f'length + 122 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
