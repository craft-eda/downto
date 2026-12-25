-- A port of mode out or inout that an instance of a component leaves open is
-- associated with nothing, and only one of mode in is given its default (LRM
-- 6.5.6.3). A port map of a block is read in the block around, where the name
-- of the port can denote another signal, and a generic type of a block is
-- that of the blocks within it (DS-3, DS-6, LRM 11.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: port d : in type 0, unresolved = '0' at
-- CHECK-NEXT: port q : out type 0, unresolved = '1' at
-- CHECK-NEXT: port r : inout type 0, unresolved at
-- CHECK: unit 1: work.top(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: block 1 b in 0: block at
-- CHECK-NEXT: generic t : type is type 0 at
-- CHECK-NEXT: port s : in type 0, unresolved at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: signal i : type 0, unresolved at
-- CHECK-NEXT: block 2 c in 1: block at
-- CHECK-NEXT: port s : in type 0, unresolved at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: instance u in block 0: unit 0 [component work.top(a).leaf] at
-- CHECK-NEXT: port 0 => '1'
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => open
-- CHECK-NEXT: instance v in block 1: unit 0 [component work.top(a).leaf] at
-- CHECK-NEXT: port 0 => '1'
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => open
-- CHECK-NEXT: instance w in block 0: unit 0 [component work.top(a).leaf] at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => open
-- FILE: t.vhd
entity leaf is
  port (d : in bit := '0'; q : out bit := '1'; r : inout bit);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  component leaf is
    port (d : in bit := '1'; q : out bit := '1'; r : inout bit := '1');
  end component;
  signal s : bit;
begin
  u : leaf;
  b : block
    generic (type t);
    generic map (t => bit);
    port (s : in t);
    port map (s => s);
    signal i : t;
  begin
    c : block
      port (s : in t);
      port map (s => s);
    begin
    end block;
    v : leaf;
  end block;
  w : leaf port map (d => s);
end architecture;
