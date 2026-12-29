-- The elements of one value have different index ranges, and the declaration of
-- the object leaves them open. No range is that of all of them, so the range is
-- not known, whichever element comes first (LRM 5.3.2.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: type 2: bit_vector = std.standard.bit_vector array (type 0 range unknown 0) of type 1
-- CHECK: type 3: words = work.p.words array (type 0 range 0 to 1) of type 2
-- CHECK: type 4: std.standard.bit_vector array (type 0 range 0 to 1) of type 1
-- CHECK: type 5: work.p.words array (type 0 range 0 to 1) of type 4
-- CHECK: unknown 1: the subtype of port i of component box: error, DT0472
-- CHECK: unknown 2: the actual of port i of instance part: error, DT0472
-- CHECK: unknown 3: the subtype of port i of component box: error, DT0472
-- CHECK: constant c : type 3 = ("01" (0 to 1), "111" (0 to 2)) (0 to 1)
-- CHECK: constant d : type 5 = ("01" (0 to 1), "11" (0 to 1)) (0 to 1)
-- CHECK: port i : in unknown 1
-- CHECK: port 0 => unknown 2
-- CHECK: port i : in unknown 3
-- CHECK: port 0 => ("01" (0 to 1), "111" (0 to 2)) (0 to 1)
-- CHECK: port i : in type 5
-- CHECK: port 0 => ("01" (0 to 1), "11" (0 to 1)) (0 to 1)
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: an index range of constant c is open, and the value has no element that gives it (LRM 5.3.2.2)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives i(0 to 1)(0) the subtype bit_vector(0 to 1) and i(0 to 1)(1) the subtype bit_vector(0 to 2)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives i(0) the subtype bit_vector(0 to 1) and i(1) the subtype bit_vector(0 to 2)
-- CHECK-NOT: error[
-- FILE: t.vhd
package p is
  type words is array (natural range <>) of bit_vector;
end package;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  component box is
    port (i : in words);
  end component;
  constant c : words := ("01", "111");
  constant d : words := ("01", "11");
begin
  part : box port map (i(0 to 1) => ("01", "111"), i(2) => "01");
  whole : box port map (i => ("01", "111"));
  same : box port map (i => ("01", "11"));
end architecture;
