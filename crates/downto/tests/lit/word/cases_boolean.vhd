-- A condition made from the choices of a case statement is of type BOOLEAN. In a design
-- unit that does not use the type only a case statement that needs no such condition is
-- lowered (WS-8, WS-9). An alternative that is left out of a condition is one of the others.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q(0) : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case i, 0: a, 1 | 2: b, 3: '1'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a condition that a case statement makes in a design unit without the type BOOLEAN is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a condition that a case statement makes in a design unit without the type BOOLEAN is not lowered by this version of the stage
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: sources of q: item 0, process 1, process 2; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(1) has no item: a condition that a case statement makes in a design unit without the type BOOLEAN is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(2) has no item: a condition that a case statement makes in a design unit without the type BOOLEAN is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (a, b : in bit; i : in integer range 0 to 3; q : out bit_vector(0 to 2));
end entity;
architecture rtl of top is
begin
  process (all) begin
    case i is
      when 0 => q(0) <= a;
      when 1 | 2 => q(0) <= b;
      when 3 => q(0) <= '1';
    end case;
  end process;
  process (all) begin
    case i is
      when 0 => q(1) <= a;
      when others => null;
    end case;
  end process;
  with i select q(2) <= a when 0, unaffected when others;
end architecture;
