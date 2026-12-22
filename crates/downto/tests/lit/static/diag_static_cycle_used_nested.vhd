-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in an architecture is used in a process and in a function inside it.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(rtl) architecture t.vhd
-- CHECK-NEXT:   type lb : subtype unknown
-- CHECK-NEXT:   72..78 0 to 1 : local
-- CHECK-NEXT:   72..73 0 : local
-- CHECK-NEXT:   77..78 1 : local
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   105..111 0 to 1 : local
-- CHECK-NEXT:   105..106 0 : local
-- CHECK-NEXT:   110..111 1 : local
-- CHECK-NEXT:   subtype s4 : subtype unknown
-- CHECK-NEXT:   type r4 : subtype unknown
-- CHECK-NEXT:   179..193 0 to s4'length : unknown
-- CHECK-NEXT:   179..180 0 : local
-- CHECK-NEXT:   184..193 s4'length : unknown
-- CHECK-NEXT:   subtype s5 : subtype unknown
-- CHECK-NEXT:   type r5 : subtype unknown
-- CHECK-NEXT:   275..289 0 to s5'length : unknown
-- CHECK-NEXT:   275..276 0 : local
-- CHECK-NEXT:   280..289 s5'length : unknown
-- CHECK-NEXT:   314..315 0 : local
-- CHECK-NEXT: t.vhd:83..84: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture rtl of e is
  type a;
  type lb is array (0 to 1) of a;
  type a is array (0 to 1) of lb;
begin
  process
    subtype s4 is lb;
    type r4 is range 0 to s4'length;
    function f return natural is
      subtype s5 is lb;
      type r5 is range 0 to s5'length;
    begin
      return 0;
    end;
  begin
    wait;
  end process;
end;
