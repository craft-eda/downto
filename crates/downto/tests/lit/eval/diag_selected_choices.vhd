-- A selected assignment stands for a case statement, a matching one with
-- the question mark, and its choices follow the rules of one (LRM 10.9):
-- of a signal (10.5.4), forced (10.5.4) or of a variable (10.6.4), and the
-- concurrent one (11.6). Each faulty statement has a legal twin before it.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: t.vhd:336..340: error[DT0439]: this value is given by more than one choice of this selected signal assignment (LRM 11.6, 10.9)
-- CHECK-NEXT: t.vhd:456..460: error[DT0439]: this choice matches an earlier choice of this matching selected signal assignment (LRM 11.6, 10.9)
-- CHECK-NEXT: t.vhd:588..589: error[DT0438]: the choices give 2 of the 4 values of length 2 of this expression, without others (LRM 10.5.4, 10.9)
-- CHECK-NEXT: t.vhd:723..726: error[DT0440]: this choice has 1 elements, so it is no value of the subtype of the expression, which has 2 (LRM 10.6.4, 10.9)
-- CHECK-NEXT: t.vhd:789..790: error[DT0438]: values with elements other than '0', '1', 'L' and 'H' of this expression are given by no choice of this matching selected variable assignment, without others (LRM 10.6.4, 10.9)
-- CHECK-NEXT: t.vhd:938..942: error[DT0439]: this value is given by more than one choice of this selected force assignment (LRM 10.5.4, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
  port (s : in bit_vector(1 downto 0); u : in std_ulogic_vector(1 downto 0));
end entity;
architecture a of e is
  signal x1, x2, x3, x4, x5, x6, x7, x8 : integer;
begin
  with s select x1 <= 1 when "00" | "01", 2 when "10" | "11";
  with s select x2 <= 1 when "00" | "01", 2 when "01" | "11";
  with u select? x3 <= 1 when "1-", 2 when "01", 3 when others;
  with u select? x4 <= 1 when "1-", 2 when "-1", 3 when others;
  process (all)
    variable v : integer;
  begin
    with s select x5 <= 1 when "00", 2 when others;
    with s select x6 <= 1 when "00", 2 when "11";
    with s select v := 1 when "00", 2 when others;
    with s select v := 1 when "00", 2 when "0", 3 when others;
    with u select? v := 1 when "--";
    with u select? v := 1 when "-0", 2 when "-1";
    with s select x7 <= force 1 when "00", 2 when others;
    with s select x8 <= force 1 when "00", 2 when "00", 3 when others;
  end process;
end architecture;
