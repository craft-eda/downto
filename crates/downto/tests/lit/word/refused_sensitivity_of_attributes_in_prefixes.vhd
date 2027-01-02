-- An attribute of an array or of its type reads no value of the array, so an
-- index with one in a prefix does not make a process wait for it. A function
-- that reads the array is then one that the process does not follow (WS-5, LRM
-- 10.2, 16.2.3, decision 0073). One that looks at an event reads the signal.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process high in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for v(0)
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process length in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for v(0)
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process every in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK: process moving in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for v(0)
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process named in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for v(0)
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process event in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge of a signal is used in another way than as a condition of a register
-- CHECK-NEXT: without item: q(5)
-- CHECK-NEXT: sources of q: item 0, process 0, process 1, process 3, process 4, process 5; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: process high has no items: the process does not wait for v(0) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: process length has no items: the process does not wait for v(0) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: process moving has no items: the process does not wait for v(0) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: process named has no items: the process does not wait for v(0) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: process event has no items: an edge of a signal is used in another way than as a condition of a register (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (v, w : in bit_vector(1 downto 0); i : in integer range 0 to 3; q : out bit_vector(0 to 5));
end entity;
architecture rtl of top is
  type rec is record f : bit; end record;
  type recs is array (0 to 3) of rec;
  signal pipe : recs;
  impure function rd return bit is begin return v(0); end function;
begin
  high : q(0) <= pipe(pipe'high).f xor rd;
  length : q(1) <= pipe(v'length).f xor rd;
  every : process (all) begin q(2) <= pipe(v'length).f; end process;
  moving : q(3) <= pipe(i + v'length - 2).f xor rd;
  named : q(4) <= pipe(bit'pos(w(v'high - 1))).f xor rd;
  event : q(5) <= pipe(boolean'pos(v'event)).f xor rd;
end architecture;
