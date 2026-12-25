-- A block statement is a region with its generics, ports and declarations and
-- what its maps associate with them (DS-6, LRM 11.2, 14.5.2). A guarded block
-- declares the signal GUARD.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 0 range 0 to 1) of type 1
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 0 range 4 to 7) of type 1
-- CHECK-NEXT: type 7: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK-NEXT: port q : out type 2, unresolved at
-- CHECK-NEXT: constant width : type 3 = 4 at
-- CHECK-NEXT: block 1 plain in 0: block at
-- CHECK-NEXT: signal s : type 1, unresolved at
-- CHECK-NEXT: block 2 inner in 1: block at
-- CHECK-NEXT: signal s : type 4, unresolved at
-- CHECK-NEXT: block 3 headed in 0: block at
-- CHECK-NEXT: generic w : type 3 = 4 at
-- CHECK-NEXT: generic half : type 3 = 2 at
-- CHECK-NEXT: port i : in type 2, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved = '1' at
-- CHECK-NEXT: port o : out type 5, unresolved at
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => q(1 downto 0)
-- CHECK-NEXT: signal local : type 6, unresolved at
-- CHECK-NEXT: block 4 always in 0: block guarded by true at
-- CHECK-NEXT: signal guard : type 7, unresolved at
-- FILE: t.vhd
entity top is
  port (
    d  : in bit_vector(3 downto 0);
    q  : out bit_vector(3 downto 0));
end entity;
architecture rtl of top is
  constant width : positive := 4;
begin
  plain : block is
    signal s : bit;
  begin
    inner : block is
      signal s : bit_vector(0 to 1);
    begin
    end block;
  end block;
  headed : block is
    generic (
      w : positive;
      half : positive := 2);
    generic map (
      w => width);
    port (
      i : in bit_vector(w - 1 downto 0);
      e : in bit := '1';
      o : out bit_vector(half - 1 downto 0));
    port map (
      i => d,
      o => q(1 downto 0));
    signal local : bit_vector(w to 7);
  begin
  end block;
  always : block (true) is
  begin
  end block;
end architecture;
