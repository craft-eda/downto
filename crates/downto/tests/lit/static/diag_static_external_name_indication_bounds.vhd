-- The expressions of the subtype indication of an external name are typed
-- like those of any subtype indication, so its bounds have their classes
-- (LRM 8.7, 9.4.2): an element of a locally static constant (x1), an
-- attribute of an element of one (x2), an operator of STANDARD (x3) and a
-- predefined function (x4) are locally static, so the indication is, and
-- the 'LENGTH of an alias of the name is a locally static choice (LRM
-- 6.6.2, 9.4.2 f, 10.9). A bound that reads a generic is only globally
-- static (x5). An element, a slice and a record element of an object are
-- objects of their own subtypes as attribute prefixes (LRM 6.4.1, 8.3 to
-- 8.5, 9.4.2 f), locally static here (cg(1), cg(0 to 1), cr.f) or only
-- appropriate for a globally static attribute (sg(1); LRM 9.4.3).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.t entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   36..37 3 : local
-- CHECK-NEXT: work.t(a) architecture t.vhd
-- CHECK-NEXT:   type iv : subtype local
-- CHECK-NEXT:   88..94 0 to 1 : local
-- CHECK-NEXT:   88..89 0 : local
-- CHECK-NEXT:   93..94 1 : local
-- CHECK-NEXT:   constant ca : local subtype local
-- CHECK-NEXT:   130..136 (4, 5) : local
-- CHECK-NEXT:   131..132 4 : local
-- CHECK-NEXT:   134..135 5 : local
-- CHECK-NEXT:   type uu : subtype none
-- CHECK-NEXT:   constant cg : local subtype local
-- CHECK-NEXT:   210..216 0 to 1 : local
-- CHECK-NEXT:   210..211 0 : local
-- CHECK-NEXT:   215..216 1 : local
-- CHECK-NEXT:   218..228 3 downto 0 : local
-- CHECK-NEXT:   218..219 3 : local
-- CHECK-NEXT:   227..228 0 : local
-- CHECK-NEXT:   233..249 (others => x"0") : local
-- CHECK-NEXT:   244..248 x"0" : local
-- CHECK-NEXT:   type rf : subtype local
-- CHECK-NEXT:   286..296 3 downto 0 : local
-- CHECK-NEXT:   286..287 3 : local
-- CHECK-NEXT:   295..296 0 : local
-- CHECK-NEXT:   constant cr : local subtype local
-- CHECK-NEXT:   333..344 (f => x"0") : local
-- CHECK-NEXT:   339..343 x"0" : local
-- CHECK-NEXT:   363..369 0 to 1 : local
-- CHECK-NEXT:   363..364 0 : local
-- CHECK-NEXT:   368..369 1 : local
-- CHECK-NEXT:   371..381 g downto 0 : global
-- CHECK-NEXT:   371..372 g : global
-- CHECK-NEXT:   380..381 0 : local
-- CHECK-NEXT:   408..418 3 downto 0 : local
-- CHECK-NEXT:   408..409 3 : local
-- CHECK-NEXT:   417..418 0 : local
-- CHECK-NEXT:   alias x1 : unknown subtype local
-- CHECK-NEXT:   435..479 <<signal .t.q : bit_vector(ca(1) downto 0)>> : unknown
-- CHECK-NEXT:   alias x2 : unknown subtype local
-- CHECK-NEXT:   495..544 <<signal .t.q : bit_vector(cg(1)'high downto 0)>> : unknown
-- CHECK-NEXT:   alias x3 : unknown subtype local
-- CHECK-NEXT:   560..606 <<signal .t.q : bit_vector(abs(-3) downto 0)>> : unknown
-- CHECK-NEXT:   alias x4 : unknown subtype local
-- CHECK-NEXT:   622..674 <<signal .t.q : bit_vector(minimum(3, 2) downto 0)>> : unknown
-- CHECK-NEXT:   alias x5 : unknown subtype global
-- CHECK-NEXT:   690..730 <<signal .t.q : bit_vector(g downto 0)>> : unknown
-- CHECK-NEXT:   776..777 0 : local
-- CHECK-NEXT:   796..797 n : none
-- CHECK-NEXT:   812..821 x1'length : local
-- CHECK-NEXT:   812..814 x1 : unknown
-- CHECK-NEXT:   842..856 x2'length + 10 : local
-- CHECK-NEXT:   842..851 x2'length : local
-- CHECK-NEXT:   842..844 x2 : unknown
-- CHECK-NEXT:   854..856 10 : local
-- CHECK-NEXT:   877..891 x3'length + 20 : local
-- CHECK-NEXT:   877..886 x3'length : local
-- CHECK-NEXT:   877..879 x3 : unknown
-- CHECK-NEXT:   889..891 20 : local
-- CHECK-NEXT:   912..926 x4'length + 30 : local
-- CHECK-NEXT:   912..921 x4'length : local
-- CHECK-NEXT:   912..914 x4 : unknown
-- CHECK-NEXT:   924..926 30 : local
-- CHECK-NEXT:   947..961 x5'length + 40 : global
-- CHECK-NEXT:   947..956 x5'length : global
-- CHECK-NEXT:   947..949 x5 : unknown
-- CHECK-NEXT:   959..961 40 : local
-- CHECK-NEXT:   982..999 cg(1)'length + 50 : local
-- CHECK-NEXT:   982..994 cg(1)'length : local
-- CHECK-NEXT:   982..987 cg(1) : local
-- CHECK-NEXT:   982..984 cg : local
-- CHECK-NEXT:   985..986 1 : local
-- CHECK-NEXT:   997..999 50 : local
-- CHECK-NEXT:   1020..1042 cg(0 to 1)'length + 60 : local
-- CHECK-NEXT:   1020..1037 cg(0 to 1)'length : local
-- CHECK-NEXT:   1020..1030 cg(0 to 1) : local
-- CHECK-NEXT:   1020..1022 cg : local
-- CHECK-NEXT:   1023..1029 0 to 1 : local
-- CHECK-NEXT:   1023..1024 0 : local
-- CHECK-NEXT:   1028..1029 1 : local
-- CHECK-NEXT:   1040..1042 60 : local
-- CHECK-NEXT:   1063..1079 cr.f'length + 70 : local
-- CHECK-NEXT:   1063..1074 cr.f'length : local
-- CHECK-NEXT:   1063..1067 cr.f : local
-- CHECK-NEXT:   1063..1065 cr : local
-- CHECK-NEXT:   1077..1079 70 : local
-- CHECK-NEXT:   1100..1117 sg(1)'length + 80 : global
-- CHECK-NEXT:   1100..1112 sg(1)'length : global
-- CHECK-NEXT:   1100..1105 sg(1) : none
-- CHECK-NEXT:   1100..1102 sg : none
-- CHECK-NEXT:   1103..1104 1 : local
-- CHECK-NEXT:   1115..1117 80 : local
-- CHECK-NEXT: t.vhd:947..961: error[DT0386]: this choice is only globally static, as the subtype of x5 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1100..1117: error[DT0386]: this choice is only globally static, as the subtype of this part of sg is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity t is generic (g : natural := 3); end;
architecture a of t is
  type iv is array (0 to 1) of integer;
  constant ca : iv := (4, 5);
  type uu is array (natural range <>) of bit_vector;
  constant cg : uu(0 to 1)(3 downto 0) := (others => x"0");
  type rf is record f : bit_vector(3 downto 0); end record;
  constant cr : rf := (f => x"0");
  signal sg : uu(0 to 1)(g downto 0);
  signal q : bit_vector(3 downto 0);
  alias x1 is <<signal .t.q : bit_vector(ca(1) downto 0)>>;
  alias x2 is <<signal .t.q : bit_vector(cg(1)'high downto 0)>>;
  alias x3 is <<signal .t.q : bit_vector(abs(-3) downto 0)>>;
  alias x4 is <<signal .t.q : bit_vector(minimum(3, 2) downto 0)>>;
  alias x5 is <<signal .t.q : bit_vector(g downto 0)>>;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when x1'length => null;
      when x2'length + 10 => null;
      when x3'length + 20 => null;
      when x4'length + 30 => null;
      when x5'length + 40 => null;
      when cg(1)'length + 50 => null;
      when cg(0 to 1)'length + 60 => null;
      when cr.f'length + 70 => null;
      when sg(1)'length + 80 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
