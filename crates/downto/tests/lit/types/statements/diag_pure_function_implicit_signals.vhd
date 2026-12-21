-- A pure function references no implicit signal whose explicit ancestor is
-- declared outside it, nor the implicit signal GUARD of a block around it
-- (LRM 4.3), and reading 'LAST_VALUE reads its prefix (LRM 6.5.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:196..197: error[DT0342]: s is a signal declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NEXT: t.vhd:276..277: error[DT0342]: r is a signal declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NEXT: t.vhd:357..358: error[DT0342]: t is a signal declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NEXT: t.vhd:443..444: error[DT0342]: u is a signal declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NEXT: t.vhd:526..527: error[DT0342]: w is a signal declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NEXT: t.vhd:653..658: error[DT0342]: guard is an implicit signal declared outside this pure function, which cannot reference it (LRM 4.3)
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  signal s : bit;
  signal r : bit;
  signal t : bit;
  signal u : bit;
  signal w : bit;

  function steady return boolean is
  begin
    return s'stable;
  end function;

  function calm return boolean is
  begin
    return r'quiet(1 ns);
  end function;

  function late return bit is
  begin
    return t'delayed(1 ns);
  end function;

  function touched return bit is
  begin
    return u'transaction;
  end function;

  function before return bit is
  begin
    return w'last_value;
  end function;
begin
  b : block (s = '1') is
    function guarded_now return boolean is
    begin
      return guard;
    end function;
  begin
  end block b;
end architecture a;
