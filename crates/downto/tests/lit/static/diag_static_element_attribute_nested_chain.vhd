-- The element subtypes of nested array types are followed however deep
-- they nest: 'ELEMENT applied as many times as the types nest denotes a
-- subtype that is locally static when the innermost element subtype is,
-- and globally static when it depends on a generic, so its 'LENGTH is
-- reported as a case choice at every depth (LRM 9.4.2 f, 10.9, 16.2.3).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.dp entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   39..40 3 : local
-- CHECK-NEXT: work.dp(a) architecture t.vhd
-- CHECK-NEXT:   subtype gw : subtype global
-- CHECK-NEXT:   99..109 g downto 0 : global
-- CHECK-NEXT:   99..100 g : global
-- CHECK-NEXT:   108..109 0 : local
-- CHECK-NEXT:   type g1 : subtype none
-- CHECK-NEXT:   type g2 : subtype none
-- CHECK-NEXT:   201..207 0 to 1 : local
-- CHECK-NEXT:   201..202 0 : local
-- CHECK-NEXT:   206..207 1 : local
-- CHECK-NEXT:   type g3 : subtype none
-- CHECK-NEXT:   254..260 0 to 1 : local
-- CHECK-NEXT:   254..255 0 : local
-- CHECK-NEXT:   259..260 1 : local
-- CHECK-NEXT:   type g4 : subtype none
-- CHECK-NEXT:   307..313 0 to 1 : local
-- CHECK-NEXT:   307..308 0 : local
-- CHECK-NEXT:   312..313 1 : local
-- CHECK-NEXT:   type g5 : subtype none
-- CHECK-NEXT:   360..366 0 to 1 : local
-- CHECK-NEXT:   360..361 0 : local
-- CHECK-NEXT:   365..366 1 : local
-- CHECK-NEXT:   subtype lw : subtype local
-- CHECK-NEXT:   396..406 3 downto 0 : local
-- CHECK-NEXT:   396..397 3 : local
-- CHECK-NEXT:   405..406 0 : local
-- CHECK-NEXT:   type l1 : subtype none
-- CHECK-NEXT:   type l2 : subtype none
-- CHECK-NEXT:   498..504 0 to 1 : local
-- CHECK-NEXT:   498..499 0 : local
-- CHECK-NEXT:   503..504 1 : local
-- CHECK-NEXT:   type l3 : subtype none
-- CHECK-NEXT:   551..557 0 to 1 : local
-- CHECK-NEXT:   551..552 0 : local
-- CHECK-NEXT:   556..557 1 : local
-- CHECK-NEXT:   type l4 : subtype none
-- CHECK-NEXT:   604..610 0 to 1 : local
-- CHECK-NEXT:   604..605 0 : local
-- CHECK-NEXT:   609..610 1 : local
-- CHECK-NEXT:   type l5 : subtype none
-- CHECK-NEXT:   657..663 0 to 1 : local
-- CHECK-NEXT:   657..658 0 : local
-- CHECK-NEXT:   662..663 1 : local
-- CHECK-NEXT:   constant c5 : local subtype local
-- CHECK-NEXT:   685..691 0 to 1 : local
-- CHECK-NEXT:   685..686 0 : local
-- CHECK-NEXT:   690..691 1 : local
-- CHECK-NEXT:   696..760 (others => (others => (others => (others => (others => x"0"))))) : local
-- CHECK-NEXT:   707..759 (others => (others => (others => (others => x"0")))) : local
-- CHECK-NEXT:   718..758 (others => (others => (others => x"0"))) : local
-- CHECK-NEXT:   729..757 (others => (others => x"0")) : local
-- CHECK-NEXT:   740..756 (others => x"0") : local
-- CHECK-NEXT:   751..755 x"0" : local
-- CHECK-NEXT:   806..807 0 : local
-- CHECK-NEXT:   826..827 n : none
-- CHECK-NEXT:   842..875 g3'element'element'element'length : global
-- CHECK-NEXT:   896..941 g4'element'element'element'element'length + 1 : global
-- CHECK-NEXT:   896..937 g4'element'element'element'element'length : global
-- CHECK-NEXT:   940..941 1 : local
-- CHECK-NEXT:   962..1015 g5'element'element'element'element'element'length + 5 : global
-- CHECK-NEXT:   962..1011 g5'element'element'element'element'element'length : global
-- CHECK-NEXT:   1014..1015 5 : local
-- CHECK-NEXT:   1036..1081 l4'element'element'element'element'length + 2 : local
-- CHECK-NEXT:   1036..1077 l4'element'element'element'element'length : local
-- CHECK-NEXT:   1080..1081 2 : local
-- CHECK-NEXT:   1102..1155 l5'element'element'element'element'element'length + 3 : local
-- CHECK-NEXT:   1102..1151 l5'element'element'element'element'element'length : local
-- CHECK-NEXT:   1154..1155 3 : local
-- CHECK-NEXT:   1176..1229 c5'element'element'element'element'element'length + 4 : local
-- CHECK-NEXT:   1176..1225 c5'element'element'element'element'element'length : local
-- CHECK-NEXT:   1228..1229 4 : local
-- CHECK-NEXT: t.vhd:842..875: error[DT0386]: this choice is only globally static, as the subtype g3'element'element'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:896..941: error[DT0386]: this choice is only globally static, as the subtype g4'element'element'element'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:962..1015: error[DT0386]: this choice is only globally static, as the subtype g5'element'element'element'element'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity dp is
  generic (g : natural := 3);
end;
architecture a of dp is
  subtype gw is bit_vector(g downto 0);
  type g1 is array (natural range <>) of gw;
  type g2 is array (natural range <>) of g1(0 to 1);
  type g3 is array (natural range <>) of g2(0 to 1);
  type g4 is array (natural range <>) of g3(0 to 1);
  type g5 is array (natural range <>) of g4(0 to 1);
  subtype lw is bit_vector(3 downto 0);
  type l1 is array (natural range <>) of lw;
  type l2 is array (natural range <>) of l1(0 to 1);
  type l3 is array (natural range <>) of l2(0 to 1);
  type l4 is array (natural range <>) of l3(0 to 1);
  type l5 is array (natural range <>) of l4(0 to 1);
  constant c5 : l5(0 to 1) := (others => (others => (others => (others => (others => x"0")))));
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when g3'element'element'element'length => null;
      when g4'element'element'element'element'length + 1 => null;
      when g5'element'element'element'element'element'length + 5 => null;
      when l4'element'element'element'element'length + 2 => null;
      when l5'element'element'element'element'element'length + 3 => null;
      when c5'element'element'element'element'element'length + 4 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
