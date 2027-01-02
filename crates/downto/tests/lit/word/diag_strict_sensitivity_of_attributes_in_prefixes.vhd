-- Strict mode reports the signals in an index of a prefix, and not an array
-- whose range alone is looked at there (WS-5, LRM 10.2, 16.2.3, DT0921).
-- RUN: not downto word --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process high in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process length in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process every in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process moving in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process named in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process event in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(5)
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0700]: process high has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process length has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process every has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process moving has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process named has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal w, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process event has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal v, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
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
