-- The actual of a generic type can be made of a generic type of the design
-- entity around the instance: a record or array of it, and that of an
-- instance of the same design entity further up. Each has what the generic
-- type denotes there (DS-3, LRM 6.5.3, 14.3.3.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: nibble = std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: pair = work.mid(a).pair record (first : type 2; second : type 2)
-- CHECK-NEXT: generic u : type is type 3 at
-- CHECK-NEXT: port p : in type 3, unresolved at
-- CHECK-NEXT: signal s : type 3, unresolved at
-- CHECK: unit 1: work.leaf(a)
-- CHECK: type 0: std.standard.integer range 0 to 1
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: nibble = std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: list = work.mid(a).list array (type 0 range 0 to 1) of type 3
-- CHECK-NEXT: generic u : type is type 4 at
-- CHECK-NEXT: port p : in type 4, unresolved at
-- CHECK-NEXT: signal s : type 4, unresolved at
-- CHECK: unit 2: work.leaf(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: nibble = std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: pair = work.mid(a).pair record (first : type 2; second : type 2)
-- CHECK-NEXT: type 4: pair = work.mid(a).pair record (first : type 3; second : type 3)
-- CHECK-NEXT: generic u : type is type 4 at
-- CHECK-NEXT: port p : in type 4, unresolved at
-- CHECK-NEXT: signal s : type 4, unresolved at
-- CHECK: unit 3: work.leaf(a)
-- CHECK: type 0: std.standard.integer range 0 to 1
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: nibble = std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: pair = work.mid(a).pair record (first : type 3; second : type 3)
-- CHECK-NEXT: type 5: list = work.mid(a).list array (type 0 range 0 to 1) of type 4
-- CHECK-NEXT: generic u : type is type 5 at
-- CHECK-NEXT: port p : in type 5, unresolved at
-- CHECK-NEXT: signal s : type 5, unresolved at
-- CHECK: unit 4: work.mid(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: nibble = std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: pair = work.mid(a).pair record (first : type 2; second : type 2)
-- CHECK-NEXT: type 4: pair = work.mid(a).pair record (first : type 3; second : type 3)
-- CHECK-NEXT: type 5: std.standard.integer range 0 to 1
-- CHECK-NEXT: type 6: list = work.mid(a).list array (type 5 range 0 to 1) of type 3
-- CHECK-NEXT: generic t : type is type 3 at
-- CHECK-NEXT: generic depth : type 0 = 0 at
-- CHECK-NEXT: signal x : type 4, unresolved at
-- CHECK-NEXT: signal y : type 6, unresolved at
-- CHECK-NEXT: instance u1 in block 0: unit 2 at
-- CHECK-NEXT: port 0 => x
-- CHECK-NEXT: instance u2 in block 0: unit 3 at
-- CHECK-NEXT: port 0 => y
-- CHECK: unit 5: work.mid(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: nibble = std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: pair = work.mid(a).pair record (first : type 2; second : type 2)
-- CHECK-NEXT: type 4: std.standard.integer range 0 to 1
-- CHECK-NEXT: type 5: list = work.mid(a).list array (type 4 range 0 to 1) of type 2
-- CHECK-NEXT: generic t : type is type 2 at
-- CHECK-NEXT: generic depth : type 0 = 1 at
-- CHECK-NEXT: signal x : type 3, unresolved at
-- CHECK-NEXT: signal y : type 5, unresolved at
-- CHECK-NEXT: block 1 more in 0: alternative 0 at
-- CHECK-NEXT: instance u1 in block 0: unit 0 at
-- CHECK-NEXT: port 0 => x
-- CHECK-NEXT: instance u2 in block 0: unit 1 at
-- CHECK-NEXT: port 0 => y
-- CHECK-NEXT: instance m in block 1: unit 4 at
-- CHECK: unit 6: work.leaf(a)
-- CHECK: type 0: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 1: pair = work.mid(a).pair record (first : type 0; second : type 0)
-- CHECK-NEXT: generic u : type is type 1 at
-- CHECK-NEXT: port p : in type 1, unresolved at
-- CHECK-NEXT: signal s : type 1, unresolved at
-- CHECK: unit 7: work.leaf(a)
-- CHECK: type 0: std.standard.integer range 0 to 1
-- CHECK-NEXT: type 1: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 2: list = work.mid(a).list array (type 0 range 0 to 1) of type 1
-- CHECK-NEXT: generic u : type is type 2 at
-- CHECK-NEXT: port p : in type 2, unresolved at
-- CHECK-NEXT: signal s : type 2, unresolved at
-- CHECK: unit 8: work.mid(a)
-- CHECK: type 0: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: pair = work.mid(a).pair record (first : type 0; second : type 0)
-- CHECK-NEXT: type 3: std.standard.integer range 0 to 1
-- CHECK-NEXT: type 4: list = work.mid(a).list array (type 3 range 0 to 1) of type 0
-- CHECK-NEXT: generic t : type is type 0 at
-- CHECK-NEXT: generic depth : type 1 = 0 at
-- CHECK-NEXT: signal x : type 2, unresolved at
-- CHECK-NEXT: signal y : type 4, unresolved at
-- CHECK-NEXT: instance u1 in block 0: unit 6 at
-- CHECK-NEXT: port 0 => x
-- CHECK-NEXT: instance u2 in block 0: unit 7 at
-- CHECK-NEXT: port 0 => y
-- CHECK: unit 9: work.top(a)
-- CHECK: instance m1 in block 0: unit 5 at
-- CHECK-NEXT: instance m2 in block 0: unit 8 at
-- FILE: t.vhd
entity leaf is
  generic (type u);
  port (p : in u);
end entity;

architecture a of leaf is
  signal s : u;
begin
end architecture;

entity mid is
  generic (type t; depth : natural);
end entity;

architecture a of mid is
  type pair is record
    first, second : t;
  end record;
  type list is array (0 to 1) of t;
  signal x : pair;
  signal y : list;
begin
  u1 : entity work.leaf generic map (u => pair) port map (p => x);
  u2 : entity work.leaf generic map (u => list) port map (p => y);
  more : if depth > 0 generate
    m : entity work.mid generic map (t => pair, depth => depth - 1);
  end generate;
end architecture;

entity top is
end entity;

architecture a of top is
  subtype nibble is bit_vector(3 downto 0);
begin
  m1 : entity work.mid generic map (t => nibble, depth => 1);
  m2 : entity work.mid generic map (t => boolean, depth => 0);
end architecture;
