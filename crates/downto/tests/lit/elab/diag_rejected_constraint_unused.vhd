-- A subtype indication whose constraint typing rejects (DT0309) denotes
-- no known subtype wherever it stands: a range or index constraint of
-- another type, in a signal, constant, subtype, element or record element
-- declaration, a process variable and the actual of a generic type. It is
-- dumped as `?` and its bounds are not evaluated, so no DT0400 follows.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant c : character = 'x'
-- CHECK-NEXT:   signal s1 : ?
-- CHECK-NEXT:   signal s2 : ?
-- CHECK-NEXT:   constant k1 : ?
-- CHECK-NEXT:   signal s3 : ?
-- CHECK-NEXT:   signal s4 : ?
-- CHECK-NEXT:   signal s5 : ?
-- CHECK-NEXT:   signal s6 : integer range 0 to 3
-- CHECK-NEXT:   u1: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u2: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u3: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u4: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u5: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out integer range 0 to 3
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     variable v1 : ?
-- CHECK-NEXT:     variable v2 : ?
-- CHECK-NEXT:     variable v3 : ?
-- CHECK-NEXT: t.vhd:286..294: error[DT0309]: the range constraint is a range of universal_real, but must be of integer
-- CHECK-NEXT: t.vhd:321..329: error[DT0309]: the index constraint is a range of character, but must be of integer
-- CHECK-NEXT: t.vhd:362..372: error[DT0309]: the range constraint is a range of universal_real, but must be of integer
-- CHECK-NEXT: t.vhd:409..417: error[DT0309]: the range constraint is a range of universal_real, but must be of integer
-- CHECK-NEXT: t.vhd:493..501: error[DT0309]: the range constraint is a range of universal_real, but must be of integer
-- CHECK-NEXT: t.vhd:550..558: error[DT0309]: the index constraint is a range of character, but must be of integer
-- CHECK-NEXT: t.vhd:660..670: error[DT0309]: the range constraint is a range of universal_real, but must be of integer
-- CHECK-NEXT: t.vhd:750..758: error[DT0309]: the range constraint is a range of universal_real, but must be of integer
-- CHECK-NEXT: t.vhd:835..843: error[DT0309]: the index constraint is a range of character, but must be of integer
-- CHECK-NEXT: t.vhd:916..924: error[DT0309]: the index constraint is a range of character, but must be of integer
-- CHECK-NEXT: t.vhd:1083..1091: error[DT0309]: the range constraint is a range of universal_real, but must be of integer
-- CHECK-NEXT: t.vhd:1122..1130: error[DT0309]: the index constraint is a range of character, but must be of integer
-- CHECK-NEXT: t.vhd:1165..1175: error[DT0309]: the range constraint is a range of universal_real, but must be of integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (type t);
  port (q : out t);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  constant c : character := 'x';
  type rec is record
    f : bit_vector;
  end record;
  signal s1 : integer range 0 to 1.5;
  signal s2 : bit_vector(c to 'a');
  constant k1 : integer range 0.0 to 1.0 := 0;
  subtype d1 is integer range 0 to 1.5;
  signal s3 : d1;
  type arr is array (natural range <>) of integer range 0 to 1.5;
  signal s4 : arr(0 to 1);
  signal s5 : rec(f(c to 'a'));
  signal s6 : integer range 0 to 3;
begin
  u1 : entity work.leaf generic map (t => integer range 0.0 to 1.0) port map (q => open);
  u2 : entity work.leaf generic map (t => integer range 0 to 1.5) port map (q => open);
  u3 : entity work.leaf generic map (t => bit_vector(c to 'a')) port map (q => open);
  u4 : entity work.leaf generic map (t => rec(f(c to 'a'))) port map (q => open);
  u5 : entity work.leaf generic map (t => integer range 0 to 3) port map (q => s6);
  p : process is
    variable v1 : integer range 0 to 1.5;
    variable v2 : bit_vector(1 to 'a');
    variable v3 : integer range 0.0 to 1.0 := 0;
  begin
    wait;
  end process;
end architecture;
