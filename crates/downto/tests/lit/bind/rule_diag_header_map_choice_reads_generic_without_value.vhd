-- The choices of an array aggregate are evaluated with it (LRM 9.3.3.3), so
-- a range or an expression among them that names a later generic, or the one
-- associated, reads an object without a value (LRM 14.3.3.1, 14.3.3.2,
-- 14.4.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:81..82: error[DT0224]: generic b is read here for the association of a, which is elaborated before that of b, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK-NEXT: t.vhd:41..42: note: declared here
-- CHECK-NEXT: t.vhd:190..191: error[DT0224]: generic b is read here for the association of a, which is elaborated before that of b, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK-NEXT: t.vhd:155..156: note: declared here
-- CHECK-NEXT: t.vhd:327..328: error[DT0224]: generic b is read here for the association of a, which is elaborated before that of b, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK-NEXT: t.vhd:273..274: note: declared here
-- CHECK-NEXT: t.vhd:436..437: error[DT0224]: generic b is read here for the association of a, which is elaborated before that of b, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK-NEXT: t.vhd:401..402: note: declared here
-- CHECK-NEXT: t.vhd:561..562: error[DT0224]: generic b is read here for the association of a, which is elaborated before that of b, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK-NEXT: t.vhd:522..523: note: declared here
-- CHECK-NOT: error
-- FILE: t.vhd
package p1 is
  generic (a : bit_vector; b : natural);
  generic map (a => (1 to b => '0'), b => 1);
end package;
package p2 is
  generic (a : bit_vector; b : natural);
  generic map (a => (b downto 0 => '0'), b => 1);
end package;
package p3 is
  generic (a : bit_vector; b : natural);
  generic map (a => (natural range 0 to b => '0'), b => 1);
end package;
package p4 is
  generic (a : bit_vector; b : natural);
  generic map (a => (b + 1 => '0'), b => 1);
end package;
package p5 is
  generic (a : bit_vector(0 to 1); b : natural);
  generic map (a => (0 | b + 1 => '0'), b => 0);
end package;
