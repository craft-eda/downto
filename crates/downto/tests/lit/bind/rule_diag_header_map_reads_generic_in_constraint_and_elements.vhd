-- The range constraint of the actual of a generic type is evaluated with its
-- association (LRM 14.3.3.3), and the values of the elements of an aggregate
-- with the aggregate (LRM 9.3.3.3), so a later generic read there has no
-- value yet (LRM 14.3.3.1, 14.4.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:86..87: error[DT0224]: generic n is read here for the association of t, which is elaborated before that of n, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK-NEXT: t.vhd:33..34: note: declared here
-- CHECK-NEXT: t.vhd:196..197: error[DT0224]: generic n is read here for the association of a, which is elaborated before that of n, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK-NEXT: t.vhd:160..161: note: declared here
-- CHECK-NEXT: t.vhd:324..325: error[DT0224]: generic n is read here for the association of a, which is elaborated before that of n, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK-NEXT: t.vhd:273..274: note: declared here
-- CHECK-NOT: error
-- FILE: t.vhd
package p1 is
  generic (type t; n : natural);
  generic map (t => integer range 0 to n, n => 3);
end package;
package p2 is
  generic (a : bit_vector(0 to 1); n : bit);
  generic map (a => ('0', n), n => '1');
end package;
package p3 is
  generic (a : bit_vector(0 to 1); n : bit);
  generic map (a => (0 => '0', others => n), n => '1');
end package;
