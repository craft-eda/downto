-- An alias of a subprogram needs a signature (LRM 6.6.3 b). Without one it
-- denotes nothing, which is reported at the alias alone, whether one or
-- several procedures have the name: a concurrent statement or a
-- configuration specification that names it (LRM 7.3.1, 11.4, 11.7.1) is not
-- reported again.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:322..325: error[DT0218]: alias one of procedure pr needs a signature
-- CHECK-NEXT: t.vhd:348..351: error[DT0218]: alias two of procedure over needs a signature
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  procedure pr;
  procedure over;
  procedure over (x : integer);
end package;
package body p is
  procedure pr is begin end procedure;
  procedure over is begin end procedure;
  procedure over (x : integer) is begin end procedure;
end package body;
entity top is
end entity;
architecture a of top is
  alias one is work.p.pr;
  alias two is work.p.over;
  alias again is one;
  for all : one use open;
begin
  u1 : one;
  u2 : two;
  u3 : two (1);
  u4 : again;
end architecture;
