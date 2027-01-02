-- A clock that is an element of an array by an attribute of an array is a static
-- name. The process waits for this element alone, so a wait statement with it
-- gives a register in strict mode too (WS-8, LRM 8.1, 9.4.2, 9.4.3, 10.2, 16.2.3,
-- decision 0073).
-- RUN: downto word --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clks(1).b from '0' to '1': d
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register q(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clks(2).b from '0' to '1': d
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register q(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clks(2).b from '0' to '1': d
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: register q(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clks(1).b from '0' to '1': d
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: register q(4) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clks(2).b from '0' to '1': d
-- CHECK: process in block 3 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: register q(5) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clks(2).b from '0' to '1': d
-- CHECK: sources of q: item 0, item 1, item 2, item 3, item 4, item 5; unresolved
-- FILE: t.vhd
entity top is
  generic (n : integer := 2);
  port (d : in bit; v : in bit_vector(3 downto 0); q : out bit_vector(0 to 5));
end entity;
architecture rtl of top is
  type rec is record b : bit; end record;
  type recs is array (natural range <>) of rec;
  signal clks : recs(1 to 2);
begin
  process begin wait until clks(clks'low).b = '1'; q(0) <= d; end process;
  process begin wait until clks(v'length - n).b = '1'; q(1) <= d; end process;
  process begin wait until clks(clks'subtype'high).b = '1'; q(2) <= d; end process;
  process (all) begin
    if clks(clks'low).b'event and clks(clks'low).b = '1' then q(3) <= d; end if;
  end process;
  q(4) <= d when clks(clks'right).b'event and clks(clks'right).b = '1';
  parts : for k in clks'range generate
    last : if k = clks'high generate
      process begin wait until clks(k + clks'length - n).b = '1'; q(5) <= d; end process;
    end generate;
  end generate;
end architecture;
