-- The anonymous signal of a port map of a block is one of the region around the
-- block statement (WS-11, LRM 6.5.6.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: block 1 g in 0: alternative 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 2 k in 1: block at t.vhd:{{[0-9.]+}}
-- CHECK: port 0 => (a xor b) : type 3
-- CHECK-NEXT: port 1 => c
-- CHECK-NEXT: port 2 => q(0)
-- CHECK-NEXT: block 3 g2 in 0: alternative 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 4 k in 3: block at t.vhd:{{[0-9.]+}}
-- CHECK: port 0 => (a or b) : type 3
-- CHECK-NEXT: port 1 => q(1)
-- CHECK: data: (i and j)
-- CHECK: data: i
-- CHECK-NEXT: signal <k.i> in block 1 for block 2 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <k.i> : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (a xor b)
-- CHECK-NEXT: signal <k.i> in block 3 for block 4 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <k.i> : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (a or b)
-- CHECK-NEXT: sources of q: block 2 connection 2, block 4 connection 1; unresolved
-- CHECK-NEXT: sources of o: item 0; unresolved
-- CHECK-NEXT: sources of o: item 1; unresolved
-- FILE: t.vhd
entity top is
  port (a, b, c : in bit; q : out bit_vector(0 to 1));
end entity;
architecture rtl of top is
begin
  g : if true generate
    -- The signal of the port map is declared around the block.
    k : block
      port (i, j : in bit; o : out bit);
      port map (i => a xor b, j => c, o => q(0));
    begin
      o <= i and j;
    end block;
  end generate;
  -- Two labels, the same name.
  g2 : if true generate
    k : block
      port (i : in bit; o : out bit);
      port map (i => a or b, o => q(1));
    begin
      o <= i;
    end block;
  end generate;
end architecture;
