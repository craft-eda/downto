-- A value that is not known is an unknown with its reason, once for all that the
-- specification decorates (DS-5, DS-12): an error in the expression, in the
-- declaration of the attribute, or none, where the tool does not evaluate the
-- expression or the value is outside the subtype (LRM 14.4.3.2). An error of
-- what is decorated is no reason.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: unknown 0: the initial value of signal c: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: unknown 1: the value of constant k: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: unknown 2: the value of attribute n: error, DT0206 at t.vhd:{{[0-9.]+}}: absent is not declared
-- CHECK-NEXT: unknown 3: the subtype of attribute lost: error, DT0206 at t.vhd:{{[0-9.]+}}: nowhere is not declared
-- CHECK-NEXT: unknown 4: the value of attribute low: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of attribute low is not evaluated (failed) (in work.top(rtl))
-- CHECK-NEXT: unknown 5: the value of attribute n: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of attribute n is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: unknown 6: the value of attribute n: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK: attribute work.top(rtl).n of signal a : type 1 = unknown 2 at
-- CHECK-NEXT: attribute work.top(rtl).n of signal b : type 1 = unknown 2 at
-- CHECK-NEXT: attribute work.top(rtl).lost of signal a : unknown 3 = unknown 3 at
-- CHECK-NEXT: attribute work.top(rtl).low of signal a : type 2 = unknown 4 at
-- CHECK-NEXT: attribute work.top(rtl).n of signal c : type 1 = unknown 5 at
-- CHECK-NEXT: attribute work.top(rtl).low of signal c : type 2 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).n of signal d : type 1 = unknown 6 at
-- CHECK-NOT: attribute work
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  attribute n : integer;
  attribute low : positive;
  attribute lost : nowhere;
  signal a, b : bit;
  signal c : bit := missing;
  signal d : bit;
  constant k : integer := missing;
  attribute n of a, b : signal is 1 + absent;
  attribute lost of a : signal is 2;
  attribute low of a : signal is 0;
  attribute n of c : signal is a'n;
  attribute low of c : signal is 3;
  attribute n of d : signal is k;
  attribute n of gone : signal is 4;
begin
end architecture;
