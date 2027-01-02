-- A wait statement with a condition and no sensitivity clause waits for the
-- signals in the index expressions of a prefix. One with a clause waits for its
-- names alone (WS-5, LRM 10.2, decision 0073).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: latch q : type 1, start wait on mem, i, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (expr 2.d = '1')
-- CHECK-NEXT: data: expr 2.e
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for i
-- CHECK-NEXT: without item: r
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign t : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: mem(k).e
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK-NEXT: sources of r: process 1; unresolved
-- CHECK-NEXT: sources of t: item 1; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of r has no item: the process does not wait for i (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (i, k : in integer range 0 to 3; q, r, t : out bit);
end entity;
architecture rtl of top is
  type rec is record d, e : bit; end record;
  type recs is array (0 to 3) of rec;
  signal mem : recs;
  begin
  process begin wait until mem(i).d = '1'; q <= mem(i).e; end process;
  -- A sensitivity clause is as it is written.
  process begin wait on mem until mem(i).d = '1'; r <= mem(i).e; end process;
  process (all)
    impure function read return bit is begin return mem(k).e; end function;
  begin
    t <= read;
  end process;
end architecture;
