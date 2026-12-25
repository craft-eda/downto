-- An expression that typing leaves at its limit makes the names around it
-- unknown for the same reason, through the prefixes of attributes too, so
-- none of them is deferred without a diagnostic: the warning DT0418 is given
-- once, at the outermost. Here the index of an element is a chain of 122
-- 'BASE attributes, one more than typing follows, and the element is the
-- prefix of one attribute or of two. ok is the twin with 121, which has
-- no warning.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK:   constant work.p.ok
-- CHECK-NEXT:   constant work.p.deep : deferred (typing)
-- CHECK-NEXT:   constant work.p.nested : deferred (typing)
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0418]: not evaluated: this expression nests too deeply
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0418]: not evaluated: this expression nests too deeply
-- CHECK-NOT: warning
-- FILE: t.vhd
package p is
  type t is array (0 to 1) of string(1 to 3);
  constant v : t := ("abc", "def");
  signal s : t;
  constant ok : natural := v(integer'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'pos(1))'length;
  constant deep : natural := v(integer'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'pos(1))'length;
  constant nested : boolean := s(integer'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'pos(1))'delayed'event;
end package;
