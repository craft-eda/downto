-- Each form of name an alias can denote has its subtype by its own rule,
-- per level of element subtypes; a form that is not followed is globally
-- static where it can never be locally static, and unknown otherwise
-- (LRM 5.3.2.2, 5.3.3, 6.6.2, 8.3 to 8.5, 8.7, 9.4.2, 9.4.3, 10.9,
-- 16.2.3):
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
-- name is not followed (at); a dereference of an access type whose
-- designated subtype is not fully constrained takes its index ranges from
-- the allocator and is globally static (ad); an alias of an external name
-- has the subtype of its subtype indication where that is fully
-- constrained (ax locally static, ay globally static), and one that is
-- not takes its index ranges from the object at elaboration and is
-- globally static (az).
-- A slice or an indexed name of an object is an object (LRM 6.4.1, 8.4,
-- 8.5), so as an attribute prefix it has the class of its subtype, here
-- locally static (LRM 9.4.2 f). A dereference is not a static name, so
-- the alias ad of one is an error (DT0333; LRM 6.6.2 c, 8.1); it keeps
-- its class.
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
-- CHECK-NEXT:   alias ax : unknown subtype local
-- CHECK-NEXT:   923..966 <<constant .fm.k : bit_vector(3 downto 0)>> : unknown
-- CHECK-NEXT:   alias ay : unknown subtype global
-- CHECK-NEXT:   982..1023 <<signal .fm.q : bit_vector(g downto 0)>> : unknown
-- CHECK-NEXT:   alias az : unknown subtype unknown
-- CHECK-NEXT:   1039..1068 <<signal .fm.r : bit_vector>> : unknown
-- CHECK-NEXT:   1114..1115 0 : local
-- CHECK-NEXT:   alias ad : none subtype unknown
-- CHECK-NEXT:   1172..1178 pv.all : none
-- CHECK-NEXT:   1172..1174 pv : none
-- CHECK-NEXT:   1197..1198 n : none
-- CHECK-NEXT:   1213..1235 a2'subtype'length + 10 : local
-- CHECK-NEXT:   1213..1230 a2'subtype'length : local
-- CHECK-NEXT:   1233..1235 10 : local
-- CHECK-NEXT:   1256..1270 a2'length + 11 : local
-- CHECK-NEXT:   1256..1265 a2'length : local
-- CHECK-NEXT:   1256..1258 a2 : global
-- CHECK-NEXT:   1268..1270 11 : local
-- CHECK-NEXT:   1291..1313 a2'element'length + 12 : local
-- CHECK-NEXT:   1291..1308 a2'element'length : local
-- CHECK-NEXT:   1311..1313 12 : local
-- CHECK-NEXT:   1334..1356 a4'element'length + 20 : local
-- CHECK-NEXT:   1334..1351 a4'element'length : local
-- CHECK-NEXT:   1354..1356 20 : local
-- CHECK-NEXT:   1377..1391 a4'length + 21 : global
-- CHECK-NEXT:   1377..1386 a4'length : global
-- CHECK-NEXT:   1377..1379 a4 : none
-- CHECK-NEXT:   1389..1391 21 : local
-- CHECK-NEXT:   1412..1427 as1'length + 30 : global
-- CHECK-NEXT:   1412..1422 as1'length : global
-- CHECK-NEXT:   1412..1415 as1 : global
-- CHECK-NEXT:   1425..1427 30 : local
-- CHECK-NEXT:   1448..1462 ai'length + 40 : local
-- CHECK-NEXT:   1448..1457 ai'length : local
-- CHECK-NEXT:   1448..1450 ai : global
-- CHECK-NEXT:   1460..1462 40 : local
-- CHECK-NEXT:   1483..1498 aee'length + 50 : local
-- CHECK-NEXT:   1483..1493 aee'length : local
-- CHECK-NEXT:   1483..1486 aee : global
-- CHECK-NEXT:   1496..1498 50 : local
-- CHECK-NEXT:   1519..1534 ass'length + 60 : local
-- CHECK-NEXT:   1519..1529 ass'length : local
-- CHECK-NEXT:   1519..1522 ass : global
-- CHECK-NEXT:   1532..1534 60 : local
-- CHECK-NEXT:   1555..1578 ass'element'length + 61 : local
-- CHECK-NEXT:   1555..1573 ass'element'length : local
-- CHECK-NEXT:   1576..1578 61 : local
-- CHECK-NEXT:   1599..1621 ar'element'length + 70 : local
-- CHECK-NEXT:   1599..1616 ar'element'length : local
-- CHECK-NEXT:   1619..1621 70 : local
-- CHECK-NEXT:   1642..1656 ap'length + 80 : global
-- CHECK-NEXT:   1642..1651 ap'length : global
-- CHECK-NEXT:   1642..1644 ap : none
-- CHECK-NEXT:   1654..1656 80 : local
-- CHECK-NEXT:   1677..1690 p'length + 81 : global
-- CHECK-NEXT:   1677..1685 p'length : global
-- CHECK-NEXT:   1677..1678 p : none
-- CHECK-NEXT:   1688..1690 81 : local
-- CHECK-NEXT:   1711..1725 aa'length + 90 : local
-- CHECK-NEXT:   1711..1720 aa'length : local
-- CHECK-NEXT:   1711..1713 aa : global
-- CHECK-NEXT:   1723..1725 90 : local
-- CHECK-NEXT:   1746..1761 at'length + 100 : unknown
-- CHECK-NEXT:   1746..1755 at'length : unknown
-- CHECK-NEXT:   1746..1748 at : none
-- CHECK-NEXT:   1758..1761 100 : local
-- CHECK-NEXT:   1782..1797 ad'length + 110 : global
-- CHECK-NEXT:   1782..1791 ad'length : global
-- CHECK-NEXT:   1782..1784 ad : none
-- CHECK-NEXT:   1794..1797 110 : local
-- CHECK-NEXT:   1818..1833 ax'length + 111 : local
-- CHECK-NEXT:   1818..1827 ax'length : local
-- CHECK-NEXT:   1818..1820 ax : unknown
-- CHECK-NEXT:   1830..1833 111 : local
-- CHECK-NEXT:   1854..1869 ay'length + 112 : global
-- CHECK-NEXT:   1854..1863 ay'length : global
-- CHECK-NEXT:   1854..1856 ay : unknown
-- CHECK-NEXT:   1866..1869 112 : local
-- CHECK-NEXT:   1890..1905 az'length + 113 : global
-- CHECK-NEXT:   1890..1899 az'length : global
-- CHECK-NEXT:   1890..1892 az : unknown
-- CHECK-NEXT:   1902..1905 113 : local
-- CHECK-NEXT:   1926..1949 cg(0 to 1)'length + 120 : local
-- CHECK-NEXT:   1926..1943 cg(0 to 1)'length : local
-- CHECK-NEXT:   1926..1936 cg(0 to 1) : global
-- CHECK-NEXT:   1926..1928 cg : global
-- CHECK-NEXT:   1929..1935 0 to 1 : local
-- CHECK-NEXT:   1929..1930 0 : local
-- CHECK-NEXT:   1934..1935 1 : local
-- CHECK-NEXT:   1946..1949 120 : local
-- CHECK-NEXT:   1970..1988 cg(1)'length + 121 : local
-- CHECK-NEXT:   1970..1982 cg(1)'length : local
-- CHECK-NEXT:   1970..1975 cg(1) : global
-- CHECK-NEXT:   1970..1972 cg : global
-- CHECK-NEXT:   1973..1974 1 : local
-- CHECK-NEXT:   1985..1988 121 : local
-- CHECK-NEXT:   2009..2026 sr.f'length + 122 : unknown
-- CHECK-NEXT:   2009..2020 sr.f'length : unknown
-- CHECK-NEXT:   2009..2013 sr.f : none
-- CHECK-NEXT:   2009..2011 sr : none
-- CHECK-NEXT:   2023..2026 122 : local
-- CHECK-NEXT: t.vhd:1172..1178: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:1377..1391: error[DT0386]: this choice is only globally static, as the subtype of a4 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1412..1427: error[DT0386]: this choice is only globally static, as the subtype of as1 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1642..1656: error[DT0386]: this choice is only globally static, as the subtype of ap is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1677..1690: error[DT0386]: this choice is only globally static, as the subtype of p is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1782..1797: error[DT0386]: this choice is only globally static, as the subtype of ad is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1854..1869: error[DT0386]: this choice is only globally static, as the subtype of ay is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1890..1905: error[DT0386]: this choice is only globally static, as the subtype of az is not locally static: it must be locally static (LRM 9.4.2, 10.9)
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
  alias ay is <<signal .fm.q : bit_vector(g downto 0)>>;
  alias az is <<signal .fm.r : bit_vector>>;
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
      when ay'length + 112 => null;
      when az'length + 113 => null;
      when cg(0 to 1)'length + 120 => null;
      when cg(1)'length + 121 => null;
      when sr.f'length + 122 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
