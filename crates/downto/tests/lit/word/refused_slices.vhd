-- Assignments to slices with bounds that are not static without an item: the
-- number of elements is not known, or every execution is an error (WS-8).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an assignment to a slice with a number of elements that is not known is not lowered by this version of the stage
-- CHECK-NEXT: without item: s0
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a value with 3 elements is assigned to a slice with 4, which is an error (LRM 10.5.2.2, 10.6.2.2)
-- CHECK-NEXT: without item: s1
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a value with 3 elements is assigned to a slice with 4, which is an error (LRM 10.5.2.2, 10.6.2.2)
-- CHECK-NEXT: without item: s2
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a slice with 9 elements has a bound outside the index range of its prefix, which has 8 (LRM 8.5)
-- CHECK-NEXT: without item: s3
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the slice has the direction downto and its prefix the direction to, which is an error (LRM 8.5)
-- CHECK-NEXT: without item: s4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the slice has the direction downto and its prefix the direction to, which is an error (LRM 8.5)
-- CHECK-NEXT: without item: s5
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a slice with the direction downto has an aggregate with a part of the other direction as its value, which is an error (LRM 9.3.3.3)
-- CHECK-NEXT: without item: s6
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an index of an alias that is not static is not lowered by this version of the stage
-- CHECK-NEXT: without item: s7
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the choice others of a slice next to another one is not lowered by this version of the stage
-- CHECK-NEXT: without item: s8
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an aggregate of this form for a slice is not lowered by this version of the stage
-- CHECK-NEXT: without item: s9
-- CHECK-NEXT: sources of s0: process 0; unresolved
-- CHECK-NEXT: sources of s1: process 1; unresolved
-- CHECK-NEXT: sources of s2: process 2; unresolved
-- CHECK-NEXT: sources of s3: process 3; unresolved
-- CHECK-NEXT: sources of s5: process 5; unresolved
-- CHECK-NEXT: sources of s6: process 6; unresolved
-- CHECK-NEXT: sources of s7: process 7; unresolved
-- CHECK-NEXT: sources of s8: process 8; unresolved
-- CHECK-NEXT: sources of s9: process 9; unresolved
-- CHECK-NEXT: sources of s4: process 4; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s4 has no item: the slice has the direction downto and its prefix the direction to, which is an error (LRM 8.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s5 has no item: the slice has the direction downto and its prefix the direction to, which is an error (LRM 8.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s0 has no item: an assignment to a slice with a number of elements that is not known is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s1 has no item: a value with 3 elements is assigned to a slice with 4, which is an error (LRM 10.5.2.2, 10.6.2.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s2 has no item: a value with 3 elements is assigned to a slice with 4, which is an error (LRM 10.5.2.2, 10.6.2.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s3 has no item: a slice with 9 elements has a bound outside the index range of its prefix, which has 8 (LRM 8.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s6 has no item: a slice with the direction downto has an aggregate with a part of the other direction as its value, which is an error (LRM 9.3.3.3) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s7 has no item: an index of an alias that is not static is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s8 has no item: the choice others of a slice next to another one is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s9 has no item: an aggregate of this form for a slice is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (a, b : in bit; n, m : in natural range 0 to 3; d : in bit_vector(7 downto 0);
        up : in bit_vector(0 to 7));
end entity;
architecture rtl of top is
  signal s0, s1, s2, s3, s5, s6, s7, s8, s9 : bit_vector(7 downto 0);
  signal s4 : bit_vector(0 to 7);
  alias l : bit_vector(0 to 7) is s7;
  procedure put(signal s : out bit_vector) is
  begin
    s(n + 1 downto n) <= (others => a);
  end procedure;
  function low(v : bit_vector; k : natural) return bit_vector is
  begin
    return v(k + 1 downto k);
  end function;
begin
  -- Neither the bounds nor the value tell.
  process (all)
  begin
    s0 <= d;
    s0(n downto m) <= d(n downto m);
  end process;
  -- LRM 10.5.2.2: there is a matching element for each element.
  process (all)
  begin
    s1 <= d;
    s1(n + 3 downto n) <= d(2 downto 0);
  end process;
  process (all)
  begin
    s2 <= d;
    s2(n + 3 downto n) <= d(n + 2 downto n);
  end process;
  -- LRM 8.5: no slice of eight elements is that long.
  process (all)
  begin
    s3 <= d;
    s3(n + 8 downto n) <= d & a;
  end process;
  -- LRM 8.5: the direction is that of the prefix.
  process (all)
  begin
    s4 <= up;
    put(s4);
  end process;
  process (all)
  begin
    s5 <= low(up, n) & "000000";
  end process;
  -- LRM 9.3.3.3: and that of the parts of an aggregate.
  process (all)
  begin
    s6 <= d;
    s6(n + 2 downto n) <= (0 to 1 => d(1 downto 0), 2 => a);
  end process;
  -- The index values of an alias of its own.
  process (all)
  begin
    s7 <= d;
    l(n to n + 1) <= d(1 downto 0);
  end process;
  -- LRM 9.3.3.3: next to another choice, `others` needs a locally static one.
  process (all)
  begin
    s8 <= d;
    s8(n + 1 downto n) <= (0 => a, others => b);
  end process;
  -- A choice that is not static.
  process (all)
  begin
    s9 <= d;
    s9(n downto n) <= (m => a);
  end process;
end architecture;
