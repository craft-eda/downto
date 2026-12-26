-- A loop over the range of a slice outside the index range has no value for
-- its range, and no expression stands for it either: evaluation fails where
-- the loop begins (DS-9, DS-12, LRM 8.5). One whose slice is not static keeps
-- the attribute.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: unknown 0: how often the loop runs: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: how often the loop runs is not evaluated (failed) (in work.top(rtl))
-- CHECK-NEXT: signal v : type 2, unresolved at
-- CHECK-NEXT: signal n : type 0, unresolved at
-- CHECK-NEXT: signal q : type 1, unresolved at
-- CHECK-NEXT: process p in block 0: process on v(0 to 9), v, n at
-- CHECK-NEXT: unknown 0
-- CHECK-NEXT: for k : type 4 in v(n to 9)'range(1) loop at
-- CHECK-NEXT: q <= '0'
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: how often the loop runs is not evaluated (failed) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0406]: slice 0 to 9 is outside the index range 0 to 3: executing this is an error (LRM 8.5)
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  signal v : bit_vector(0 to 3);
  signal n : natural;
  signal q : bit;
begin
  p : process (all)
  begin
    for k in v(0 to 9)'range(1) loop
      q <= '1';
    end loop;
    for k in v(n to 9)'range(1) loop
      q <= '0';
    end loop;
  end process;
end architecture;
