-- Under --strict a file of a subtype whose base type leaves at most its own index
-- range open is accepted (LRM 5.5.1).
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package p is
  type byte is array (7 downto 0) of bit;
  type bytes is array (natural range <>) of byte;
  subtype pair is bytes(0 to 1);
  subtype word is string(1 to 8);
  subtype small is integer range 0 to 7;
  type f1 is file of pair;
  type f2 is file of word;
  type f3 is file of small;
end;
