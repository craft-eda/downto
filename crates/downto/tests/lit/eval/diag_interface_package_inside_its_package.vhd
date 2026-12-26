-- An interface package inside the package it names is an error (LRM 4.9,
-- 6.5.5), whatever its generic map is. It denotes no instance, so what is
-- read of it has no value, and evaluation ends: with a generic map that names
-- it again or the defaults (maps), with types and functions of it (types),
-- through aliases (aliases), through an interface package beside it (beside),
-- for instances inside its package (inner), and for instances that are their
-- own actual or that of each other (actuals).
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.actuals.h.c : deferred (instance)
-- CHECK-NEXT: constant work.actuals.d : deferred (instance)
-- CHECK-NEXT: constant work.actuals.e : deferred (instance)
-- CHECK: constant work.aliases.h.m.c : deferred (instance)
-- CHECK-NEXT: constant work.aliases.h.d : deferred (instance)
-- CHECK: constant work.beside.h.m.c : deferred (instance)
-- CHECK: constant work.inner.h.m.c : deferred (instance)
-- CHECK-NEXT: constant work.inner.h.c : deferred (instance)
-- CHECK: constant work.maps.h.c : deferred (instance)
-- CHECK-NEXT: constant work.maps.d.c : deferred (instance)
-- CHECK: constant work.types.h.c : deferred (instance)
-- CHECK: error[DT0218]: an interface package inside package h names that package
-- CHECK-NEXT: error[DT0213]: ip is used before its declaration
-- CHECK-NEXT: error[DT0218]: an interface package inside package d names that package
-- CHECK-NEXT: error[DT0218]: an interface package inside package h names that package
-- CHECK-NEXT: error[DT0218]: an interface package inside package h, which alias hh denotes, names that package
-- CHECK-NEXT: error[DT0213]: i is used before its declaration
-- CHECK-NEXT: error[DT0218]: an interface package inside package h names that package
-- CHECK-NEXT: error[DT0218]: an interface package inside package h names that package
-- CHECK-NEXT: error[DT0218]: an interface package inside package h names that package
-- CHECK-NEXT: error[DT0218]: package h is instantiated inside itself
-- CHECK-NEXT: error[DT0218]: an interface package inside package h names that package
-- CHECK-NEXT: error[DT0213]: i is used before its declaration
-- CHECK-NEXT: error[DT0213]: y is used before its declaration
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package maps is
  package h is
    generic (package ip is new h generic map (ip => ip));
    constant c : integer := ip.c;
  end package;
  package d is
    generic (package ip is new d generic map (default));
    constant c : integer := ip.ip.c;
  end package;
end package;
package types is
  package h is
    generic (package ip is new h generic map (<>));
    type t is range 0 to 3;
    constant c : ip.t := ip.t'left;
    function f return ip.t;
  end package;
end package;
package body types is
  package body h is
    function f return ip.t is
    begin
      return ip.f;
    end function;
  end package body;
end package body;
package aliases is
  package h is
    generic (k : integer);
    alias hh is h;
    package m is
      generic (package ip is new hh generic map (<>));
      alias q is ip;
      constant c : integer := q.k;
    end package;
    package i is new m generic map (ip => i);
    constant d : integer := i.c;
  end package;
end package;
package beside is
  package h is
    generic (k : integer);
    package m is
      generic (package o is new h generic map (<>);
               package ip is new o.m generic map (<>));
      constant c : integer := ip.c;
    end package;
  end package;
end package;
package inner is
  package h is
    generic (package ip is new h generic map (<>));
    package m is
      generic (package jp is new h generic map (ip => ip));
      constant c : integer := jp.c;
    end package;
    package mm is new m generic map (jp => ip);
    package mh is new h generic map (ip => ip);
    constant c : integer := mm.c + mh.c;
  end package;
end package;
package actuals is
  package h is
    generic (package ip is new h generic map (<>));
    constant c : integer := ip.c;
  end package;
  package i is new h generic map (ip => i);
  package x is new h generic map (ip => y);
  package y is new h generic map (ip => x);
  constant d : integer := i.c;
  constant e : integer := y.c;
end package;
