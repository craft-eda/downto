-- A protected type has one body (LRM 5.6.1). A type of the same name in another
-- region has its own.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:259..260: error[DT0208]: protected type t already has a body (LRM 5.6.1)
-- CHECK-NEXT: t.vhd:82..83: note: first body here
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type t is protected
  end protected;
end;
package body p is
  type t is protected body
  end protected body;
  procedure q is
    type t is protected
    end protected;
    type t is protected body
    end protected body;
  begin
  end;
  type t is protected body
  end protected body;
end;
