-- A register that reads an external name has the object by its path from the
-- root, and one that drives it is among the sources of the object, in the unit
-- of the object. A path can be absolute, relative to the block of the name, or
-- of a package, whose objects are as any name of them has them (WS-10, WS-11,
-- LRM 8.7, 14.7.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port clk : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal r : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal poke : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register r : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (r xor poke)
-- CHECK-NEXT: sources of q: item 1; unresolved
-- CHECK-NEXT: sources of r: item 0; unresolved
-- CHECK-NEXT: sources of poke: external in :top:g(1):u by :top:s; unresolved
-- CHECK: unit 1: work.spy(rtl)
-- CHECK: port clk : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:g(0):u:r : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 work.pk.ps : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 2 :top:g(1):u:q : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 3 :top:g(1):u:poke : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 4 :top:d : type 5, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3
-- CHECK-NEXT: item 0: register o(0) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' to '1': global 0
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 1: register o(1) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' to '1': global 1
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 2: register o(2) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' to '1': global 2
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 3: register :top:g(1):u:poke : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' to '1': global 4(0)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of o: item 0, item 1, item 2; unresolved
-- CHECK-NEXT: sources of :top:g(1):u:poke: item 3; unresolved
-- CHECK: unit 2: work.top(rtl)
-- CHECK: port clk : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port d : in type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 4 = 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 2 g in 0: for generate, i : type 4 = 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 1: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => clk
-- CHECK-NEXT: port 1 => d(0)
-- CHECK-NEXT: port 2 => q(0)
-- CHECK-NEXT: instance u in block 2: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => clk
-- CHECK-NEXT: port 1 => d(1)
-- CHECK-NEXT: port 2 => q(1)
-- CHECK-NEXT: instance s in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => clk
-- CHECK-NEXT: port 1 => o
-- CHECK-NEXT: sources of q: instance 0 connection 2, instance 1 connection 2; unresolved
-- CHECK-NEXT: sources of o: instance 2 connection 1; unresolved
-- FILE: t.vhd
package pk is
  signal ps : bit;
end package;
entity leaf is
  port (clk, d : in bit; q : out bit);
end entity;
architecture rtl of leaf is
  signal r, poke : bit;
begin
  process (clk) begin
    if clk'event and clk = '1' then r <= d; end if;
  end process;
  q <= r xor poke;
end architecture;
entity spy is
  port (clk : in bit; o : out bit_vector(0 to 2));
end entity;
architecture rtl of spy is
  alias pal is << signal ^.g(1).u.poke : bit >>;
begin
  process (clk) begin
    if clk'event and clk = '1' then
      o(0) <= << signal .top.g(0).u.r : bit >>;
      o(1) <= << signal @work.pk.ps : bit >>;
      o(2) <= << signal ^.g(1).u.q : bit >>;
      pal <= << signal ^.d : bit_vector(1 downto 0) >>(0);
    end if;
  end process;
end architecture;
entity top is
  port (clk : in bit; d : in bit_vector(1 downto 0);
        q : out bit_vector(1 downto 0); o : out bit_vector(0 to 2));
end entity;
architecture rtl of top is
begin
  g : for i in 0 to 1 generate
    u : entity work.leaf port map (clk, d(i), q(i));
  end generate;
  s : entity work.spy port map (clk, o);
end architecture;
