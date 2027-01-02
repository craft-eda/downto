-- In strict mode the set is that of the text. The run has an error for each
-- signal that it leaves out, and no process has an item (WS-5, LRM 10.2,
-- DT0921).
-- RUN: not downto word --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process element in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(0)
-- CHECK-NEXT: process every in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process indexed in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(2)
-- CHECK-NEXT: process slice in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: y
-- CHECK-NEXT: process nested in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(3)
-- CHECK-NEXT: process actual in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(4)
-- CHECK-NEXT: process called in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(5)
-- CHECK-NEXT: process asserted in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: process length in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: n
-- CHECK-NEXT: process both in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: q(6)
-- CHECK-NEXT: process target in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: z
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process element has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process every has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process indexed has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process slice has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process nested has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process actual has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal j, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process called has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process asserted has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process length has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process both has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process target has no items: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal l, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- FILE: t.vhd
entity top is
  port (i, j, k, l : in integer range 0 to 3; c : in bit; q : out bit_vector(0 to 6);
        y : out bit_vector(3 downto 0); n : out integer; z : out bit_vector(0 to 1));
end entity;
architecture rtl of top is
  type rec is record d : bit; s : bit_vector(3 downto 0); k : integer range 0 to 3; end record;
  type recs is array (0 to 3) of rec;
  type rows is array (0 to 3) of bit_vector(3 downto 0);
  signal mem : recs;
  signal row : rows;
  alias other : recs is mem;
  function pass(b : bit) return bit is begin return b; end function;
  procedure copy(b : in bit; signal o : out bit) is begin o <= b; end procedure;
begin
  element : q(0) <= mem(i).d;
  every : process (all) begin q(1) <= mem(i).d; end process;
  -- The text has each index of an indexed name.
  indexed : q(2) <= mem(i).s(j);
  slice : y <= row(i)(3 downto 1) & mem(j).s(k);
  nested : q(3) <= mem(mem(i).k).d;
  actual : q(4) <= pass(other(j).d);
  called : copy(mem(i).d, q(5));
  asserted : assert mem(i).d = '0';
  -- Only the index range of the prefix is looked at.
  length : n <= mem(i).s'length;
  -- The set has i by the condition, and j once.
  both : q(6) <= mem(i).d and mem(j).d and mem(j).s(0) when i = 1 else c;
  target : z(mem(l).k mod 2) <= c;
end architecture;
