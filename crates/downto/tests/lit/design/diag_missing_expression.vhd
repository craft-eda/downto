-- A declaration, map or guard condition that lacks an expression or subtype
-- has an explicit unknown in its place, which cites the syntax error there
-- (DS-12). The places with nothing to name are those of the statement or
-- declaration around them.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: port d : in type 0, unresolved = '0' at
-- CHECK-NEXT: port e : in type 0, unresolved = '0' at
-- CHECK: unit 1: work.top(a)
-- CHECK: type 0: character = std.standard.character enumeration (256 literals) range nul to 'ÿ'
-- CHECK-NEXT: type 1: text_t = work.top(a).text_t file of type 0
-- CHECK-NEXT: type 2: std.standard.file_open_kind enumeration (read_mode, write_mode, append_mode) range read_mode to append_mode
-- CHECK-NEXT: type 3: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 4: std.standard.string array (type 3 range 1 to 5) of type 0
-- CHECK-NEXT: type 5: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 6: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: unknown 0: the logical name of file f: error, DT0101 at t.vhd:{{[0-9.]+}}: expected an expression
-- CHECK-NEXT: unknown 1: the open kind of file g: error, DT0101 at t.vhd:{{[0-9.]+}}: expected an expression
-- CHECK-NEXT: unknown 2: the initial value of signal s: error, DT0101 at t.vhd:{{[0-9.]+}}: expected an expression
-- CHECK-NEXT: unknown 3: the subtype of signal t: error, DT0101 at t.vhd:{{[0-9.]+}}: expected a subtype indication
-- CHECK-NEXT: unknown 4: the actual of port d of instance u1: error, DT0101 at t.vhd:{{[0-9.]+}}: expected an expression
-- CHECK-NEXT: unknown 5: the actual of port e of instance u2: error, DT0101 at t.vhd:{{[0-9.]+}}: expected an expression
-- CHECK-NEXT: unknown 6: the guard condition: error, DT0101 at t.vhd:{{[0-9.]+}}: expected an expression
-- CHECK-NEXT: file f : type 1, open unknown 0 in read_mode at
-- CHECK-NEXT: file g : type 1, open "g.txt" (1 to 5) in unknown 1 at
-- CHECK-NEXT: signal s : type 5, unresolved = unknown 2 at
-- CHECK-NEXT: signal t : unknown 3, resolution unknown 3 at
-- CHECK-NEXT: block 1 b1 in 0: block guarded by unknown 6 at
-- CHECK-NEXT: signal guard : type 6, unresolved at
-- CHECK-NEXT: instance u1 in block 0: unit 0 at
-- CHECK-NEXT: port 0 => unknown 4
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: instance u2 in block 0: unit 0 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => unknown 5
-- FILE: t.vhd
entity leaf is
  port (d : in bit := '0'; e : in bit := '0');
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  type text_t is file of character;
  file f : text_t open read_mode is ;
  file g : text_t open is "g.txt";
  signal s : bit := ;
  signal t : ;
begin
  u1 : entity work.leaf port map (d => );
  u2 : entity work.leaf port map (d => s, );
  b1 : block (  )
  begin
  end block;
end architecture;
