-- The drives of one process with a gap between them do not hide another
-- source of a scalar past the gap (LRM 6.4.2.3): g(5) has two sources. A
-- source inside the gap, as h(2), shares no scalar and is no error.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal g : bit_vector(0 to 9)
-- CHECK-NEXT:   signal h : bit_vector(0 to 9)
-- CHECK-NEXT:   split: process
-- CHECK-NEXT:     drives g(0 to 1)
-- CHECK-NEXT:     drives g(3 to 9)
-- CHECK-NEXT:     drives h(0 to 1)
-- CHECK-NEXT:     drives h(3 to 9)
-- CHECK-NEXT:   _p1: assignment
-- CHECK-NEXT:     drives g(5)
-- CHECK-NEXT:   _p2: assignment
-- CHECK-NEXT:     drives h(2)
-- CHECK-NEXT: t.vhd:66..84: error[DT0458]: signal g(5) is not resolved and has 2 sources: process split and process _p1 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:127..280: note: a source
-- CHECK-NEXT: t.vhd:283..295: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  signal g : bit_vector(0 to 9);
  signal h : bit_vector(0 to 9);
begin
  split : process is
  begin
    g(0 to 1) <= "00";
    g(3 to 9) <= "0000000";
    h(0 to 1) <= "00";
    h(3 to 9) <= "0000000";
    wait;
  end process;
  g(5) <= '1';
  h(2) <= '1';
end architecture;
