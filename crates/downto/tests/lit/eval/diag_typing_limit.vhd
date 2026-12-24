-- DT0418 warns where typing left an expression at one of its limits, so
-- that evaluation cannot give its value: here a chain of 122 'BASE
-- attributes, one more than typing follows. The ok constant is the clean
-- twin with 121, and later, which reads deep, is deferred with it without
-- a second warning. The warning leaves the exit status 0.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.ok = 2147483647
-- CHECK-NEXT:   constant work.p.deep : deferred (typing)
-- CHECK-NEXT:   constant work.p.later : deferred (typing)
-- CHECK-NEXT: t.vhd:688..1310: warning[DT0418]: not evaluated: this expression nests too deeply for typing to follow, more than 512 levels, in a chain of more than 120 indexed names, slices, calls or selected names, or in a chain of more than 121 'BASE, 'SUBTYPE or 'ELEMENT attributes
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant ok : integer := integer'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'high;
  constant deep : integer := integer'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'base'high;
  constant later : integer := deep + 1;
end package;
