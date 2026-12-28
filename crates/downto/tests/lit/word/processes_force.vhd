-- A force or release has no driver, so one in a procedure that is never called
-- refuses nothing. One in a procedure that is called refuses the process, also
-- where no execution reaches the call (WS-5, LRM 10.5.2.1, 10.5.2.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p_force in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign x : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process p_release in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign y : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process p_called in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: z
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: process p_called has no items: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- FILE: t.vhd
entity top is
  generic (g : boolean := false);
  port (a : in bit; x, y, z : out bit);
end entity;
architecture rtl of top is
  signal s : bit;
begin
  p_force : process (all)
    procedure lp is begin s <= force '0'; end procedure;
  begin
    x <= a;
  end process;
  p_release : process (all)
    procedure lp is begin s <= release; end procedure;
  begin
    y <= a;
  end process;
  p_called : process (all)
    procedure lp is begin s <= force '0'; end procedure;
  begin
    z <= a;
    if g then
      lp;
    end if;
  end process;
end architecture;
