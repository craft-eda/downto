-- An alias whose subtype classification does not follow stays globally
-- static as an attribute prefix, so its attributes as case choices are
-- reported, as they must be where its subtype can never be locally
-- static (LRM 9.4.3, 10.9): a record element of a port or generic of
-- an unconstrained record type, whose index ranges come from the actual
-- (af, ab, agr; LRM 5.3.2.2, 9.4.3 c); the only open element of a
-- constant whose initial value depends on a generic (acr); a dereference
-- whose designated subtype is not fully constrained, constrained by its
-- allocator (ad; LRM 9.3.7), which as a dereference is not a static name
-- and is also an error (DT0333; LRM 6.6.2 c, 8.1); an
-- external name with an unconstrained subtype indication, constrained by
-- the object at elaboration (az; LRM 8.7), or with an indication that
-- depends on a generic (a1). The aliases whose subtype is followed and
-- locally static are not reported: a slice whose prefix depends on a
-- generic (a2; LRM 8.5), an indexed name and an element of an element
-- (ai, aee; LRM 8.4), a slice of a slice (ass), an alias of an alias (aa)
-- and an external name with a locally static indication (ax). An alias of
-- 'DELAYED is not followed and not reported (at).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.ex3 entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   221..222 3 : local
-- CHECK-NEXT:   generic gr : unknown subtype unknown
-- CHECK-NEXT:   237..250 (b => "0101") : local
-- CHECK-NEXT:   243..249 "0101" : local
-- CHECK-NEXT: work.ex3(a) architecture t.vhd
-- CHECK-NEXT:   constant cr : global subtype global
-- CHECK-NEXT:   344..366 (b => (0 to g => '0')) : global
-- CHECK-NEXT:   350..365 (0 to g => '0') : global
-- CHECK-NEXT:   351..357 0 to g : global
-- CHECK-NEXT:   351..352 0 : local
-- CHECK-NEXT:   356..357 g : global
-- CHECK-NEXT:   361..364 '0' : local
-- CHECK-NEXT:   alias af : none subtype unknown
-- CHECK-NEXT:   387..391 pr.f : none
-- CHECK-NEXT:   387..389 pr : none
-- CHECK-NEXT:   alias ab : none subtype unknown
-- CHECK-NEXT:   420..424 pb.b : none
-- CHECK-NEXT:   420..422 pb : none
-- CHECK-NEXT:   alias acr : global subtype unknown
-- CHECK-NEXT:   454..458 cr.b : global
-- CHECK-NEXT:   454..456 cr : global
-- CHECK-NEXT:   alias agr : unknown subtype unknown
-- CHECK-NEXT:   488..492 gr.b : unknown
-- CHECK-NEXT:   488..490 gr : unknown
-- CHECK-NEXT:   type acc : subtype local
-- CHECK-NEXT:   constant cg : global subtype global
-- CHECK-NEXT:   546..552 0 to g : global
-- CHECK-NEXT:   546..547 0 : local
-- CHECK-NEXT:   551..552 g : global
-- CHECK-NEXT:   554..564 3 downto 0 : local
-- CHECK-NEXT:   554..555 3 : local
-- CHECK-NEXT:   563..564 0 : local
-- CHECK-NEXT:   569..585 (others => x"0") : local
-- CHECK-NEXT:   580..584 x"0" : local
-- CHECK-NEXT:   constant cd : global subtype global
-- CHECK-NEXT:   606..612 0 to g : global
-- CHECK-NEXT:   606..607 0 : local
-- CHECK-NEXT:   611..612 g : global
-- CHECK-NEXT:   614..620 0 to 1 : local
-- CHECK-NEXT:   614..615 0 : local
-- CHECK-NEXT:   619..620 1 : local
-- CHECK-NEXT:   625..641 (others => "00") : local
-- CHECK-NEXT:   636..640 "00" : local
-- CHECK-NEXT:   type u3 : subtype none
-- CHECK-NEXT:   constant c3 : global subtype global
-- CHECK-NEXT:   707..713 0 to g : global
-- CHECK-NEXT:   707..708 0 : local
-- CHECK-NEXT:   712..713 g : global
-- CHECK-NEXT:   715..721 0 to 1 : local
-- CHECK-NEXT:   715..716 0 : local
-- CHECK-NEXT:   720..721 1 : local
-- CHECK-NEXT:   723..733 3 downto 0 : local
-- CHECK-NEXT:   723..724 3 : local
-- CHECK-NEXT:   732..733 0 : local
-- CHECK-NEXT:   738..766 (others => (others => x"0")) : local
-- CHECK-NEXT:   749..765 (others => x"0") : local
-- CHECK-NEXT:   760..764 x"0" : local
-- CHECK-NEXT:   793..803 3 downto 0 : local
-- CHECK-NEXT:   793..794 3 : local
-- CHECK-NEXT:   802..803 0 : local
-- CHECK-NEXT:   alias a2 : global subtype local
-- CHECK-NEXT:   825..835 cg(0 to 1) : global
-- CHECK-NEXT:   825..827 cg : global
-- CHECK-NEXT:   828..834 0 to 1 : local
-- CHECK-NEXT:   828..829 0 : local
-- CHECK-NEXT:   833..834 1 : local
-- CHECK-NEXT:   alias ai : global subtype local
-- CHECK-NEXT:   864..869 cg(1) : global
-- CHECK-NEXT:   864..866 cg : global
-- CHECK-NEXT:   867..868 1 : local
-- CHECK-NEXT:   alias aee : global subtype local
-- CHECK-NEXT:   899..907 c3(0)(1) : global
-- CHECK-NEXT:   899..904 c3(0) : global
-- CHECK-NEXT:   899..901 c3 : global
-- CHECK-NEXT:   902..903 0 : local
-- CHECK-NEXT:   905..906 1 : local
-- CHECK-NEXT:   alias ass : global subtype local
-- CHECK-NEXT:   929..947 cg(0 to 2)(0 to 1) : global
-- CHECK-NEXT:   929..939 cg(0 to 2) : global
-- CHECK-NEXT:   929..931 cg : global
-- CHECK-NEXT:   932..938 0 to 2 : local
-- CHECK-NEXT:   932..933 0 : local
-- CHECK-NEXT:   937..938 2 : local
-- CHECK-NEXT:   940..946 0 to 1 : local
-- CHECK-NEXT:   940..941 0 : local
-- CHECK-NEXT:   945..946 1 : local
-- CHECK-NEXT:   alias aa : global subtype local
-- CHECK-NEXT:   963..965 a2 : global
-- CHECK-NEXT:   alias at : none subtype unknown
-- CHECK-NEXT:   981..991 sv'delayed : none
-- CHECK-NEXT:   981..983 sv : none
-- CHECK-NEXT:   1037..1038 0 : local
-- CHECK-NEXT:   alias ad : none subtype unknown
-- CHECK-NEXT:   1092..1098 pv.all : none
-- CHECK-NEXT:   1092..1094 pv : none
-- CHECK-NEXT:   alias az : unknown subtype unknown
-- CHECK-NEXT:   1116..1146 <<signal .ex3.q : bit_vector>> : unknown
-- CHECK-NEXT:   alias a1 : unknown subtype global
-- CHECK-NEXT:   1164..1210 <<signal .ex3.q : bit_vector(g - 1 downto 0)>> : unknown
-- CHECK-NEXT:   alias ax : unknown subtype local
-- CHECK-NEXT:   1228..1270 <<signal .ex3.r : bit_vector(3 downto 0)>> : unknown
-- CHECK-NEXT:   1289..1290 n : none
-- CHECK-NEXT:   1305..1314 af'length : global
-- CHECK-NEXT:   1305..1307 af : none
-- CHECK-NEXT:   1335..1349 ab'length + 10 : global
-- CHECK-NEXT:   1335..1344 ab'length : global
-- CHECK-NEXT:   1335..1337 ab : none
-- CHECK-NEXT:   1347..1349 10 : local
-- CHECK-NEXT:   1370..1385 acr'length + 30 : global
-- CHECK-NEXT:   1370..1380 acr'length : global
-- CHECK-NEXT:   1370..1373 acr : global
-- CHECK-NEXT:   1383..1385 30 : local
-- CHECK-NEXT:   1406..1421 agr'length + 40 : global
-- CHECK-NEXT:   1406..1416 agr'length : global
-- CHECK-NEXT:   1406..1409 agr : unknown
-- CHECK-NEXT:   1419..1421 40 : local
-- CHECK-NEXT:   1442..1456 ad'length + 50 : global
-- CHECK-NEXT:   1442..1451 ad'length : global
-- CHECK-NEXT:   1442..1444 ad : none
-- CHECK-NEXT:   1454..1456 50 : local
-- CHECK-NEXT:   1477..1491 az'length + 60 : global
-- CHECK-NEXT:   1477..1486 az'length : global
-- CHECK-NEXT:   1477..1479 az : unknown
-- CHECK-NEXT:   1489..1491 60 : local
-- CHECK-NEXT:   1512..1526 a1'length + 70 : global
-- CHECK-NEXT:   1512..1521 a1'length : global
-- CHECK-NEXT:   1512..1514 a1 : unknown
-- CHECK-NEXT:   1524..1526 70 : local
-- CHECK-NEXT:   1547..1561 a2'length + 80 : local
-- CHECK-NEXT:   1547..1556 a2'length : local
-- CHECK-NEXT:   1547..1549 a2 : global
-- CHECK-NEXT:   1559..1561 80 : local
-- CHECK-NEXT:   1582..1596 ai'length + 90 : local
-- CHECK-NEXT:   1582..1591 ai'length : local
-- CHECK-NEXT:   1582..1584 ai : global
-- CHECK-NEXT:   1594..1596 90 : local
-- CHECK-NEXT:   1617..1633 aee'length + 100 : local
-- CHECK-NEXT:   1617..1627 aee'length : local
-- CHECK-NEXT:   1617..1620 aee : global
-- CHECK-NEXT:   1630..1633 100 : local
-- CHECK-NEXT:   1654..1670 ass'length + 110 : local
-- CHECK-NEXT:   1654..1664 ass'length : local
-- CHECK-NEXT:   1654..1657 ass : global
-- CHECK-NEXT:   1667..1670 110 : local
-- CHECK-NEXT:   1691..1706 aa'length + 120 : local
-- CHECK-NEXT:   1691..1700 aa'length : local
-- CHECK-NEXT:   1691..1693 aa : global
-- CHECK-NEXT:   1703..1706 120 : local
-- CHECK-NEXT:   1727..1742 ax'length + 130 : local
-- CHECK-NEXT:   1727..1736 ax'length : local
-- CHECK-NEXT:   1727..1729 ax : unknown
-- CHECK-NEXT:   1739..1742 130 : local
-- CHECK-NEXT:   1763..1778 at'length + 140 : unknown
-- CHECK-NEXT:   1763..1772 at'length : unknown
-- CHECK-NEXT:   1763..1765 at : none
-- CHECK-NEXT:   1775..1778 140 : local
-- CHECK-NEXT: work.rp package t.vhd
-- CHECK-NEXT:   type uu : subtype none
-- CHECK-NEXT:   type recu : subtype none
-- CHECK-NEXT:   type recb : subtype none
-- CHECK-NEXT: t.vhd:1092..1098: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:1305..1314: error[DT0386]: this choice is only globally static, as the subtype of af is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1335..1349: error[DT0386]: this choice is only globally static, as the subtype of ab is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1370..1385: error[DT0386]: this choice is only globally static, as the subtype of acr is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1406..1421: error[DT0386]: this choice is only globally static, as the subtype of agr is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1442..1456: error[DT0386]: this choice is only globally static, as the subtype of ad is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1477..1491: error[DT0386]: this choice is only globally static, as the subtype of az is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1512..1526: error[DT0386]: this choice is only globally static, as the subtype of a1 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package rp is
  type uu is array (natural range <>) of bit_vector;
  type recu is record f : uu; end record;
  type recb is record b : bit_vector; end record;
end;
use work.rp.all;
entity ex3 is
  generic (g : natural := 3; gr : recb := (b => "0101"));
  port (pr : in recu; pb : in recb);
end;
architecture a of ex3 is
  constant cr : recb := (b => (0 to g => '0'));
  alias af : uu is pr.f;
  alias ab : bit_vector is pb.b;
  alias acr : bit_vector is cr.b;
  alias agr : bit_vector is gr.b;
  type acc is access bit_vector;
  constant cg : uu(0 to g)(3 downto 0) := (others => x"0");
  constant cd : uu(0 to g)(0 to 1) := (others => "00");
  type u3 is array (natural range <>) of uu;
  constant c3 : u3(0 to g)(0 to 1)(3 downto 0) := (others => (others => x"0"));
  signal sv : bit_vector(3 downto 0);
  alias a2 : uu is cg(0 to 1);
  alias ai : bit_vector is cg(1);
  alias aee : bit_vector is c3(0)(1);
  alias ass : uu is cg(0 to 2)(0 to 1);
  alias aa is a2;
  alias at is sv'delayed;
begin
  process
    variable n : integer := 0;
    variable pv : acc;
    alias ad : bit_vector is pv.all;
    alias az is <<signal .ex3.q : bit_vector>>;
    alias a1 is <<signal .ex3.q : bit_vector(g - 1 downto 0)>>;
    alias ax is <<signal .ex3.r : bit_vector(3 downto 0)>>;
  begin
    case n is
      when af'length => null;
      when ab'length + 10 => null;
      when acr'length + 30 => null;
      when agr'length + 40 => null;
      when ad'length + 50 => null;
      when az'length + 60 => null;
      when a1'length + 70 => null;
      when a2'length + 80 => null;
      when ai'length + 90 => null;
      when aee'length + 100 => null;
      when ass'length + 110 => null;
      when aa'length + 120 => null;
      when ax'length + 130 => null;
      when at'length + 140 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
