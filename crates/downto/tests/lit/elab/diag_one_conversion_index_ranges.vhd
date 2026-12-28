-- A port that is read and driven, with a conversion in the actual part alone,
-- takes its open index ranges from the result of the conversion for what it
-- reads, and from the object for what it drives. Both must be the same, for a
-- part of a port too (LRM 5.3.2.2 e 3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: same: work.leaf(rtl)
-- CHECK: port q : inout bit_vector(3 downto 0)
-- CHECK: port q : inout ?
-- CHECK: port q : inout ?
-- CHECK: port q : inout ?
-- CHECK: port q : linkage ?
-- CHECK: port q : inout ?
-- CHECK: same_part: work.parts(rtl)
-- CHECK: port q : inout words(0 to 1)(3 downto 0)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual part gives inout port q the subtype bit_vector(3 downto 0) and the object it converts the subtype bit_vector(7 downto 0), but their index ranges must be the same (LRM 5.3.2.2) (in instance :top:longer)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual part gives inout port q the subtype bit_vector(3 downto 0) and the object it converts the subtype bit_vector(0 to 3), but their index ranges must be the same (LRM 5.3.2.2) (in instance :top:other_way)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual part gives inout port q the subtype bit_vector(3 downto 0) and the object it converts the subtype bit_vector(0 to 3), but their index ranges must be the same (LRM 5.3.2.2) (in instance :top:marked)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual part gives linkage port q the subtype bit_vector(3 downto 0) and the object it converts the subtype bit_vector(7 downto 0), but their index ranges must be the same (LRM 5.3.2.2) (in instance :top:linked)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual part gives inout port q(0) the subtype bit_vector(3 downto 0) and the object it converts the subtype bit_vector(7 downto 0), but their index ranges must be the same (LRM 5.3.2.2) (in instance :top:part)
-- CHECK-NOT: error[
-- CHECK-NOT: warning[
-- FILE: t.vhd
package p is
  type words is array (natural range <>) of bit_vector;
  subtype nibble is bit_vector(3 downto 0);
  function low (v : bit_vector) return nibble;
end package;
package body p is
  function low (v : bit_vector) return nibble is
  begin
    return v(3 downto 0);
  end function;
end package body;
entity leaf is
  port (q : inout bit_vector);
end entity;
architecture rtl of leaf is
begin
end architecture;
use work.p.all;
entity parts is
  port (q : inout words);
end entity;
architecture rtl of parts is
begin
end architecture;
entity link is
  port (q : linkage bit_vector);
end entity;
architecture rtl of link is
begin
end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  signal s, s1, s2 : bit_vector(7 downto 0);
  signal t, t1, t2, t3 : bit_vector(3 downto 0);
  signal u, u1 : bit_vector(0 to 3);
begin
  same : entity work.leaf port map (q => low(t));
  longer : entity work.leaf port map (q => low(s));
  other_way : entity work.leaf port map (q => low(u));
  marked : entity work.leaf port map (q => nibble(u1));
  linked : entity work.link port map (q => low(s1));
  part : entity work.parts port map (q(0) => low(s2), q(1) => t1);
  same_part : entity work.parts port map (q(0) => low(t2), q(1) => t3);
end architecture;
