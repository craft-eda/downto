-- An alias of an object has the index ranges its subtype indication leaves
-- open from the object, at every level of element subtypes, so 'ELEMENT of
-- an alias whose object has a locally static element subtype is locally
-- static: with a subtype indication that defines some levels or none,
-- without one, of a slice, of an alias and of a record element. Only the
-- alias of an object whose element subtype depends on a generic gives a
-- choice that is not locally static (LRM 6.6.2, 9.4.2 f, 10.9, 16.2.3).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.al entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   39..40 3 : local
-- CHECK-NEXT: work.al(a) architecture t.vhd
-- CHECK-NEXT:   type uu : subtype none
-- CHECK-NEXT:   type rr : subtype none
-- CHECK-NEXT:   156..162 0 to 1 : local
-- CHECK-NEXT:   156..157 0 : local
-- CHECK-NEXT:   161..162 1 : local
-- CHECK-NEXT:   164..174 3 downto 0 : local
-- CHECK-NEXT:   164..165 3 : local
-- CHECK-NEXT:   173..174 0 : local
-- CHECK-NEXT:   constant cg : global subtype global
-- CHECK-NEXT:   222..228 0 to g : global
-- CHECK-NEXT:   222..223 0 : local
-- CHECK-NEXT:   227..228 g : global
-- CHECK-NEXT:   230..240 3 downto 0 : local
-- CHECK-NEXT:   230..231 3 : local
-- CHECK-NEXT:   239..240 0 : local
-- CHECK-NEXT:   245..261 (others => x"0") : local
-- CHECK-NEXT:   256..260 x"0" : local
-- CHECK-NEXT:   constant cr : local subtype local
-- CHECK-NEXT:   285..327 (f => (others => x"0"), o => (0 => x"00")) : local
-- CHECK-NEXT:   291..307 (others => x"0") : local
-- CHECK-NEXT:   302..306 x"0" : local
-- CHECK-NEXT:   314..326 (0 => x"00") : local
-- CHECK-NEXT:   315..316 0 : local
-- CHECK-NEXT:   320..325 x"00" : local
-- CHECK-NEXT:   constant cw : global subtype global
-- CHECK-NEXT:   348..354 0 to 1 : local
-- CHECK-NEXT:   348..349 0 : local
-- CHECK-NEXT:   353..354 1 : local
-- CHECK-NEXT:   356..366 g downto 0 : global
-- CHECK-NEXT:   356..357 g : global
-- CHECK-NEXT:   365..366 0 : local
-- CHECK-NEXT:   371..398 (others => (others => '0')) : local
-- CHECK-NEXT:   382..397 (others => '0') : local
-- CHECK-NEXT:   393..396 '0' : local
-- CHECK-NEXT:   alias a1 : global subtype global
-- CHECK-NEXT:   419..421 cg : global
-- CHECK-NEXT:   alias a2 : global subtype global
-- CHECK-NEXT:   437..439 cg : global
-- CHECK-NEXT:   alias a3 : global subtype global
-- CHECK-NEXT:   460..470 cg(0 to 1) : global
-- CHECK-NEXT:   460..462 cg : global
-- CHECK-NEXT:   463..469 0 to 1 : local
-- CHECK-NEXT:   463..464 0 : local
-- CHECK-NEXT:   468..469 1 : local
-- CHECK-NEXT:   alias a4 : global subtype global
-- CHECK-NEXT:   491..493 a1 : global
-- CHECK-NEXT:   alias a5 : local subtype local
-- CHECK-NEXT:   514..518 cr.f : local
-- CHECK-NEXT:   514..516 cr : local
-- CHECK-NEXT:   alias a6 : global subtype global
-- CHECK-NEXT:   542..552 3 downto 0 : local
-- CHECK-NEXT:   542..543 3 : local
-- CHECK-NEXT:   551..552 0 : local
-- CHECK-NEXT:   557..559 cg : global
-- CHECK-NEXT:   alias a7 : global subtype global
-- CHECK-NEXT:   577..583 0 to g : global
-- CHECK-NEXT:   577..578 0 : local
-- CHECK-NEXT:   582..583 g : global
-- CHECK-NEXT:   594..596 cg : global
-- CHECK-NEXT:   alias a8 : local subtype local
-- CHECK-NEXT:   612..616 cr.o : local
-- CHECK-NEXT:   612..614 cr : local
-- CHECK-NEXT:   alias aw : global subtype global
-- CHECK-NEXT:   637..639 cw : global
-- CHECK-NEXT:   685..686 0 : local
-- CHECK-NEXT:   705..706 n : none
-- CHECK-NEXT:   721..738 a1'element'length : local
-- CHECK-NEXT:   759..780 a2'element'length + 1 : local
-- CHECK-NEXT:   759..776 a2'element'length : local
-- CHECK-NEXT:   779..780 1 : local
-- CHECK-NEXT:   801..822 a3'element'length + 2 : local
-- CHECK-NEXT:   801..818 a3'element'length : local
-- CHECK-NEXT:   821..822 2 : local
-- CHECK-NEXT:   843..864 a4'element'length + 3 : local
-- CHECK-NEXT:   843..860 a4'element'length : local
-- CHECK-NEXT:   863..864 3 : local
-- CHECK-NEXT:   885..906 a5'element'length + 4 : local
-- CHECK-NEXT:   885..902 a5'element'length : local
-- CHECK-NEXT:   905..906 4 : local
-- CHECK-NEXT:   927..948 a6'element'length + 5 : local
-- CHECK-NEXT:   927..944 a6'element'length : local
-- CHECK-NEXT:   947..948 5 : local
-- CHECK-NEXT:   969..990 a7'element'length + 6 : local
-- CHECK-NEXT:   969..986 a7'element'length : local
-- CHECK-NEXT:   989..990 6 : local
-- CHECK-NEXT:   1011..1032 a8'element'length + 7 : local
-- CHECK-NEXT:   1011..1028 a8'element'length : local
-- CHECK-NEXT:   1031..1032 7 : local
-- CHECK-NEXT:   1053..1074 aw'element'length + 8 : global
-- CHECK-NEXT:   1053..1070 aw'element'length : global
-- CHECK-NEXT:   1073..1074 8 : local
-- CHECK-NEXT: t.vhd:1053..1074: error[DT0386]: this choice is only globally static, as the subtype aw'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity al is
  generic (g : natural := 3);
end;
architecture a of al is
  type uu is array (natural range <>) of bit_vector;
  type rr is record
    f : uu(0 to 1)(3 downto 0);
    o : uu;
  end record;
  constant cg : uu(0 to g)(3 downto 0) := (others => x"0");
  constant cr : rr := (f => (others => x"0"), o => (0 => x"00"));
  constant cw : uu(0 to 1)(g downto 0) := (others => (others => '0'));
  alias a1 : uu is cg;
  alias a2 is cg;
  alias a3 : uu is cg(0 to 1);
  alias a4 : uu is a1;
  alias a5 : uu is cr.f;
  alias a6 : uu(open)(3 downto 0) is cg;
  alias a7 : uu(0 to g)(open) is cg;
  alias a8 is cr.o;
  alias aw : uu is cw;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when a1'element'length => null;
      when a2'element'length + 1 => null;
      when a3'element'length + 2 => null;
      when a4'element'length + 3 => null;
      when a5'element'length + 4 => null;
      when a6'element'length + 5 => null;
      when a7'element'length + 6 => null;
      when a8'element'length + 7 => null;
      when aw'element'length + 8 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
