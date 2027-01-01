-- A force or release counts as a signal assignment, so a process that declares
-- a procedure with one is refused, as for any signal assignment there, although
-- it never calls the procedure (WS-5, LRM 10.5.2.1, 14.7.2). Where the design has
-- the procedure the reason is `force`, and the signal is among those left without an
-- item, although no run reaches the call.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p_force in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage
-- CHECK-NEXT: without item: x
-- CHECK-NEXT: process p_conditional in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage
-- CHECK-NEXT: without item: w
-- CHECK-NEXT: process p_selected in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage
-- CHECK-NEXT: without item: v
-- CHECK-NEXT: process p_release in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage
-- CHECK-NEXT: without item: y
-- CHECK-NEXT: process p_called in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: z, s
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of v: process 2, unknown; unresolved
-- CHECK-NEXT: sources of w: process 1, unknown; unresolved
-- CHECK-NEXT: sources of x: process 0, unknown; unresolved
-- CHECK-NEXT: sources of y: process 3, unknown; unresolved
-- CHECK-NEXT: sources of z: process 4, unknown; unresolved
-- CHECK-NEXT: sources of s: process 4, unknown, effective value forced; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_force has no items: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_conditional has no items: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_selected has no items: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process p_release has no items: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: process p_called has no items: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- FILE: t.vhd
entity top is
  generic (g : boolean := false);
  port (a : in bit; v, w, x, y, z : out bit);
end entity;
architecture rtl of top is
  signal s : bit;
begin
  p_force : process (all)
    procedure lp is begin s <= force '0'; end procedure;
  begin
    x <= a;
  end process;
  p_conditional : process (all)
    procedure lp is begin s <= force '0' when a = '1' else '1'; end procedure;
  begin
    w <= a;
  end process;
  p_selected : process (all)
    procedure lp is begin with a select s <= force '0' when '1', '1' when '0'; end procedure;
  begin
    v <= a;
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
