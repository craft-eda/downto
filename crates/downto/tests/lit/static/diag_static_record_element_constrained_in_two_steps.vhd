-- A record constraint over a record subtype that already constrains the
-- same element adds to that element's constraint (LRM 5.3.3, 6.3): r1
-- constrains the element of f and r2 its index range, so f of r2 is fully
-- constrained and so are r2 and the array type a2 of it (LRM 5.1). By
-- default they are as static as their constraints, so a2'length is locally
-- static, as a3'length is (LRM 9.4.2 f, 10.9); under --strict it is
-- DT0913. A record constraint on another element leaves f as the mark
-- left it: r4 leaves the element of f open, and a4'length is only globally
-- static. r5 closes f in two steps through a record constraint of an
-- element constraint of an array (a5).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.b3 entity t.vhd
-- CHECK-NEXT: work.b3(a) architecture t.vhd
-- CHECK-NEXT:   type u2 : subtype none
-- CHECK-NEXT:   type rr : subtype none
-- CHECK-NEXT:   subtype r1 : subtype none
-- CHECK-NEXT:   178..188 3 downto 0 : local
-- CHECK-NEXT:   178..179 3 : local
-- CHECK-NEXT:   187..188 0 : local
-- CHECK-NEXT:   subtype r2 : subtype local
-- CHECK-NEXT:   213..219 0 to 1 : local
-- CHECK-NEXT:   213..214 0 : local
-- CHECK-NEXT:   218..219 1 : local
-- CHECK-NEXT:   224..234 7 downto 0 : local
-- CHECK-NEXT:   224..225 7 : local
-- CHECK-NEXT:   233..234 0 : local
-- CHECK-NEXT:   subtype r3 : subtype local
-- CHECK-NEXT:   259..265 0 to 1 : local
-- CHECK-NEXT:   259..260 0 : local
-- CHECK-NEXT:   264..265 1 : local
-- CHECK-NEXT:   267..277 3 downto 0 : local
-- CHECK-NEXT:   267..268 3 : local
-- CHECK-NEXT:   276..277 0 : local
-- CHECK-NEXT:   282..292 7 downto 0 : local
-- CHECK-NEXT:   282..283 7 : local
-- CHECK-NEXT:   291..292 0 : local
-- CHECK-NEXT:   subtype r4 : subtype none
-- CHECK-NEXT:   317..327 7 downto 0 : local
-- CHECK-NEXT:   317..318 7 : local
-- CHECK-NEXT:   326..327 0 : local
-- CHECK-NEXT:   type ar : subtype none
-- CHECK-NEXT:   subtype r5 : subtype none
-- CHECK-NEXT:   395..401 0 to 1 : local
-- CHECK-NEXT:   395..396 0 : local
-- CHECK-NEXT:   400..401 1 : local
-- CHECK-NEXT:   411..421 3 downto 0 : local
-- CHECK-NEXT:   411..412 3 : local
-- CHECK-NEXT:   420..421 0 : local
-- CHECK-NEXT:   426..436 7 downto 0 : local
-- CHECK-NEXT:   426..427 7 : local
-- CHECK-NEXT:   435..436 0 : local
-- CHECK-NEXT:   subtype a5 : subtype local
-- CHECK-NEXT:   467..473 0 to 1 : local
-- CHECK-NEXT:   467..468 0 : local
-- CHECK-NEXT:   472..473 1 : local
-- CHECK-NEXT:   type a2 : subtype local
-- CHECK-NEXT:   497..503 0 to 1 : local
-- CHECK-NEXT:   497..498 0 : local
-- CHECK-NEXT:   502..503 1 : local
-- CHECK-NEXT:   type a3 : subtype local
-- CHECK-NEXT:   532..538 0 to 1 : local
-- CHECK-NEXT:   532..533 0 : local
-- CHECK-NEXT:   537..538 1 : local
-- CHECK-NEXT:   type a4 : subtype none
-- CHECK-NEXT:   567..573 0 to 1 : local
-- CHECK-NEXT:   567..568 0 : local
-- CHECK-NEXT:   572..573 1 : local
-- CHECK-NEXT:   626..627 0 : local
-- CHECK-NEXT:   646..647 n : none
-- CHECK-NEXT:   662..671 a3'length : local
-- CHECK-NEXT:   692..706 a2'length + 10 : local
-- CHECK-NEXT:   692..701 a2'length : local
-- CHECK-NEXT:   704..706 10 : local
-- CHECK-NEXT:   727..741 a4'length + 20 : global
-- CHECK-NEXT:   727..736 a4'length : global
-- CHECK-NEXT:   739..741 20 : local
-- CHECK-NEXT:   762..776 a5'length + 30 : local
-- CHECK-NEXT:   762..771 a5'length : local
-- CHECK-NEXT:   774..776 30 : local
-- CHECK-NEXT: t.vhd:727..741: error[DT0386]: this choice is only globally static, as the subtype of a4 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity b3 is end;
architecture a of b3 is
  type u2 is array (natural range <>) of bit_vector;
  type rr is record f : u2; h : bit_vector; end record;
  subtype r1 is rr(f(open)(3 downto 0));
  subtype r2 is r1(f(0 to 1), h(7 downto 0));
  subtype r3 is rr(f(0 to 1)(3 downto 0), h(7 downto 0));
  subtype r4 is r1(h(7 downto 0));
  type ar is array (natural range <>) of rr;
  subtype r5 is ar(0 to 1)(f(open)(3 downto 0), h(7 downto 0));
  subtype a5 is r5(open)(f(0 to 1));
  type a2 is array (0 to 1) of r2;
  type a3 is array (0 to 1) of r3;
  type a4 is array (0 to 1) of r4;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when a3'length => null;
      when a2'length + 10 => null;
      when a4'length + 20 => null;
      when a5'length + 30 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
