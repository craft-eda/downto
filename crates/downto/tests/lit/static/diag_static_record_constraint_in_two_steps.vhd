-- A record constraint imposed on a record subtype that a record
-- constraint already constrains keeps the element constraints of both
-- (LRM 5.3.3, 6.3): the subtype is fully constrained where the two close
-- every element between them (r3, a3), and not static where one is left
-- open (r1, a1, a4; LRM 5.1, 9.4.2, 9.4.3), so 'LENGTH of it as a case
-- choice is only globally static (LRM 10.9).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.r3x entity t.vhd
-- CHECK-NEXT: work.r3x(a) architecture t.vhd
-- CHECK-NEXT:   type u2 : subtype none
-- CHECK-NEXT:   type rr : subtype none
-- CHECK-NEXT:   type ar : subtype none
-- CHECK-NEXT:   subtype r1 : subtype none
-- CHECK-NEXT:   219..229 3 downto 0 : local
-- CHECK-NEXT:   219..220 3 : local
-- CHECK-NEXT:   228..229 0 : local
-- CHECK-NEXT:   subtype r3 : subtype local
-- CHECK-NEXT:   254..260 0 to 1 : local
-- CHECK-NEXT:   254..255 0 : local
-- CHECK-NEXT:   259..260 1 : local
-- CHECK-NEXT:   262..272 7 downto 0 : local
-- CHECK-NEXT:   262..263 7 : local
-- CHECK-NEXT:   271..272 0 : local
-- CHECK-NEXT:   subtype a1 : subtype none
-- CHECK-NEXT:   295..301 0 to 1 : local
-- CHECK-NEXT:   295..296 0 : local
-- CHECK-NEXT:   300..301 1 : local
-- CHECK-NEXT:   305..315 3 downto 0 : local
-- CHECK-NEXT:   305..306 3 : local
-- CHECK-NEXT:   314..315 0 : local
-- CHECK-NEXT:   subtype a3 : subtype local
-- CHECK-NEXT:   346..352 0 to 1 : local
-- CHECK-NEXT:   346..347 0 : local
-- CHECK-NEXT:   351..352 1 : local
-- CHECK-NEXT:   354..364 7 downto 0 : local
-- CHECK-NEXT:   354..355 7 : local
-- CHECK-NEXT:   363..364 0 : local
-- CHECK-NEXT:   subtype a4 : subtype none
-- CHECK-NEXT:   395..401 0 to 1 : local
-- CHECK-NEXT:   395..396 0 : local
-- CHECK-NEXT:   400..401 1 : local
-- CHECK-NEXT:   445..446 0 : local
-- CHECK-NEXT:   463..464 n : none
-- CHECK-NEXT:   479..488 a3'length : local
-- CHECK-NEXT:   509..523 a4'length + 10 : global
-- CHECK-NEXT:   509..518 a4'length : global
-- CHECK-NEXT:   521..523 10 : local
-- CHECK-NEXT: t.vhd:509..523: error[DT0386]: this choice is only globally static, as the subtype of a4 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity r3x is end;
architecture a of r3x is
  type u2 is array (natural range <>) of bit_vector;
  type rr is record f : bit_vector; h : u2; end record;
  type ar is array (natural range <>) of rr;
  subtype r1 is rr(f(3 downto 0));
  subtype r3 is r1(h(0 to 1)(7 downto 0));
  subtype a1 is ar(0 to 1)(f(3 downto 0));
  subtype a3 is a1(open)(h(0 to 1)(7 downto 0));
  subtype a4 is a1(open)(h(0 to 1));
begin
  process variable n : integer := 0; begin
    case n is
      when a3'length => null;
      when a4'length + 10 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
