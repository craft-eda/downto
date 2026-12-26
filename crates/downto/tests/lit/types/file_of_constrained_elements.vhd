-- A file may hold values of a one-dimensional array with constrained elements,
-- its own index range open or not, and of a record whose fields are constrained
-- (LRM 5.5.1).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package p is
  type byte is array (7 downto 0) of bit;
  type bytes is array (natural range <>) of byte;
  type packet is record
    len : natural;
    data : bit_vector(0 to 7);
    tail : bytes(0 to 1);
  end record;
  type packets is array (0 to 3) of packet;
  type f1 is file of bytes;
  type f2 is file of packet;
  type f3 is file of packets;
  type f4 is file of string;
  type f5 is file of integer;
end;
