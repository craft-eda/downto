-- A record subtype is fully constrained only where each element is: by
-- its declaration, or by the element constraint of a record constraint
-- (LRM 5.1, 5.3.3). An array of records whose record elements an element
-- constraint leaves open, with or without (open) over a mark that gives
-- the index ranges, is therefore not a static subtype (rc, rc4, rc6, p1,
-- p2, p3, r2, q2, q4; LRM 9.4.2, 9.4.3), and 'LENGTH of it as a case
-- choice is only globally static (LRM 10.9). One that closes every
-- element, also through nested records and arrays of records, is locally
-- static (rc7, p4, r1, q1, q3), or globally static where a bound depends
-- on a generic (g1).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.rcx entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   38..39 3 : local
-- CHECK-NEXT: work.rcx(a) architecture t.vhd
-- CHECK-NEXT:   type u2 : subtype none
-- CHECK-NEXT:   type rr : subtype none
-- CHECK-NEXT:   type ar : subtype none
-- CHECK-NEXT:   subtype ra : subtype none
-- CHECK-NEXT:   245..251 0 to 1 : local
-- CHECK-NEXT:   245..246 0 : local
-- CHECK-NEXT:   250..251 1 : local
-- CHECK-NEXT:   subtype rc : subtype none
-- CHECK-NEXT:   281..291 3 downto 0 : local
-- CHECK-NEXT:   281..282 3 : local
-- CHECK-NEXT:   290..291 0 : local
-- CHECK-NEXT:   subtype rc4 : subtype none
-- CHECK-NEXT:   332..342 3 downto 0 : local
-- CHECK-NEXT:   332..333 3 : local
-- CHECK-NEXT:   341..342 0 : local
-- CHECK-NEXT:   subtype rc6 : subtype none
-- CHECK-NEXT:   374..384 3 downto 0 : local
-- CHECK-NEXT:   374..375 3 : local
-- CHECK-NEXT:   383..384 0 : local
-- CHECK-NEXT:   389..395 0 to 1 : local
-- CHECK-NEXT:   389..390 0 : local
-- CHECK-NEXT:   394..395 1 : local
-- CHECK-NEXT:   subtype rc7 : subtype local
-- CHECK-NEXT:   427..437 3 downto 0 : local
-- CHECK-NEXT:   427..428 3 : local
-- CHECK-NEXT:   436..437 0 : local
-- CHECK-NEXT:   442..448 0 to 1 : local
-- CHECK-NEXT:   442..443 0 : local
-- CHECK-NEXT:   447..448 1 : local
-- CHECK-NEXT:   450..460 7 downto 0 : local
-- CHECK-NEXT:   450..451 7 : local
-- CHECK-NEXT:   459..460 0 : local
-- CHECK-NEXT:   subtype p1 : subtype none
-- CHECK-NEXT:   483..489 0 to 1 : local
-- CHECK-NEXT:   483..484 0 : local
-- CHECK-NEXT:   488..489 1 : local
-- CHECK-NEXT:   493..503 3 downto 0 : local
-- CHECK-NEXT:   493..494 3 : local
-- CHECK-NEXT:   502..503 0 : local
-- CHECK-NEXT:   subtype p2 : subtype none
-- CHECK-NEXT:   526..532 0 to 1 : local
-- CHECK-NEXT:   526..527 0 : local
-- CHECK-NEXT:   531..532 1 : local
-- CHECK-NEXT:   536..546 3 downto 0 : local
-- CHECK-NEXT:   536..537 3 : local
-- CHECK-NEXT:   545..546 0 : local
-- CHECK-NEXT:   subtype p3 : subtype none
-- CHECK-NEXT:   578..584 0 to 1 : local
-- CHECK-NEXT:   578..579 0 : local
-- CHECK-NEXT:   583..584 1 : local
-- CHECK-NEXT:   588..598 3 downto 0 : local
-- CHECK-NEXT:   588..589 3 : local
-- CHECK-NEXT:   597..598 0 : local
-- CHECK-NEXT:   603..609 0 to 1 : local
-- CHECK-NEXT:   603..604 0 : local
-- CHECK-NEXT:   608..609 1 : local
-- CHECK-NEXT:   subtype p4 : subtype local
-- CHECK-NEXT:   632..638 0 to 1 : local
-- CHECK-NEXT:   632..633 0 : local
-- CHECK-NEXT:   637..638 1 : local
-- CHECK-NEXT:   642..652 3 downto 0 : local
-- CHECK-NEXT:   642..643 3 : local
-- CHECK-NEXT:   651..652 0 : local
-- CHECK-NEXT:   657..663 0 to 1 : local
-- CHECK-NEXT:   657..658 0 : local
-- CHECK-NEXT:   662..663 1 : local
-- CHECK-NEXT:   665..675 7 downto 0 : local
-- CHECK-NEXT:   665..666 7 : local
-- CHECK-NEXT:   674..675 0 : local
-- CHECK-NEXT:   subtype r1 : subtype local
-- CHECK-NEXT:   700..710 3 downto 0 : local
-- CHECK-NEXT:   700..701 3 : local
-- CHECK-NEXT:   709..710 0 : local
-- CHECK-NEXT:   715..721 0 to 1 : local
-- CHECK-NEXT:   715..716 0 : local
-- CHECK-NEXT:   720..721 1 : local
-- CHECK-NEXT:   723..733 7 downto 0 : local
-- CHECK-NEXT:   723..724 7 : local
-- CHECK-NEXT:   732..733 0 : local
-- CHECK-NEXT:   subtype r2 : subtype none
-- CHECK-NEXT:   758..768 3 downto 0 : local
-- CHECK-NEXT:   758..759 3 : local
-- CHECK-NEXT:   767..768 0 : local
-- CHECK-NEXT:   type rq : subtype none
-- CHECK-NEXT:   subtype q1 : subtype local
-- CHECK-NEXT:   844..854 3 downto 0 : local
-- CHECK-NEXT:   844..845 3 : local
-- CHECK-NEXT:   853..854 0 : local
-- CHECK-NEXT:   859..865 0 to 1 : local
-- CHECK-NEXT:   859..860 0 : local
-- CHECK-NEXT:   864..865 1 : local
-- CHECK-NEXT:   867..877 7 downto 0 : local
-- CHECK-NEXT:   867..868 7 : local
-- CHECK-NEXT:   876..877 0 : local
-- CHECK-NEXT:   subtype q2 : subtype none
-- CHECK-NEXT:   905..915 3 downto 0 : local
-- CHECK-NEXT:   905..906 3 : local
-- CHECK-NEXT:   914..915 0 : local
-- CHECK-NEXT:   type aq : subtype none
-- CHECK-NEXT:   subtype q3 : subtype local
-- CHECK-NEXT:   984..990 0 to 1 : local
-- CHECK-NEXT:   984..985 0 : local
-- CHECK-NEXT:   989..990 1 : local
-- CHECK-NEXT:   996..1006 3 downto 0 : local
-- CHECK-NEXT:   996..997 3 : local
-- CHECK-NEXT:   1005..1006 0 : local
-- CHECK-NEXT:   1011..1017 0 to 1 : local
-- CHECK-NEXT:   1011..1012 0 : local
-- CHECK-NEXT:   1016..1017 1 : local
-- CHECK-NEXT:   1019..1029 7 downto 0 : local
-- CHECK-NEXT:   1019..1020 7 : local
-- CHECK-NEXT:   1028..1029 0 : local
-- CHECK-NEXT:   subtype q4 : subtype none
-- CHECK-NEXT:   1053..1059 0 to 1 : local
-- CHECK-NEXT:   1053..1054 0 : local
-- CHECK-NEXT:   1058..1059 1 : local
-- CHECK-NEXT:   1065..1075 3 downto 0 : local
-- CHECK-NEXT:   1065..1066 3 : local
-- CHECK-NEXT:   1074..1075 0 : local
-- CHECK-NEXT:   1080..1086 0 to 1 : local
-- CHECK-NEXT:   1080..1081 0 : local
-- CHECK-NEXT:   1085..1086 1 : local
-- CHECK-NEXT:   subtype g1 : subtype global
-- CHECK-NEXT:   1110..1116 0 to 1 : local
-- CHECK-NEXT:   1110..1111 0 : local
-- CHECK-NEXT:   1115..1116 1 : local
-- CHECK-NEXT:   1120..1130 g downto 0 : global
-- CHECK-NEXT:   1120..1121 g : global
-- CHECK-NEXT:   1129..1130 0 : local
-- CHECK-NEXT:   1135..1141 0 to 1 : local
-- CHECK-NEXT:   1135..1136 0 : local
-- CHECK-NEXT:   1140..1141 1 : local
-- CHECK-NEXT:   1143..1153 7 downto 0 : local
-- CHECK-NEXT:   1143..1144 7 : local
-- CHECK-NEXT:   1152..1153 0 : local
-- CHECK-NEXT:   1197..1198 0 : local
-- CHECK-NEXT:   1215..1216 n : none
-- CHECK-NEXT:   1231..1240 rc'length : global
-- CHECK-NEXT:   1261..1276 rc4'length + 10 : global
-- CHECK-NEXT:   1261..1271 rc4'length : global
-- CHECK-NEXT:   1274..1276 10 : local
-- CHECK-NEXT:   1297..1312 rc6'length + 20 : global
-- CHECK-NEXT:   1297..1307 rc6'length : global
-- CHECK-NEXT:   1310..1312 20 : local
-- CHECK-NEXT:   1333..1348 rc7'length + 30 : local
-- CHECK-NEXT:   1333..1343 rc7'length : local
-- CHECK-NEXT:   1346..1348 30 : local
-- CHECK-NEXT:   1369..1383 p1'length + 40 : global
-- CHECK-NEXT:   1369..1378 p1'length : global
-- CHECK-NEXT:   1381..1383 40 : local
-- CHECK-NEXT:   1404..1418 p2'length + 50 : global
-- CHECK-NEXT:   1404..1413 p2'length : global
-- CHECK-NEXT:   1416..1418 50 : local
-- CHECK-NEXT:   1439..1453 p3'length + 60 : global
-- CHECK-NEXT:   1439..1448 p3'length : global
-- CHECK-NEXT:   1451..1453 60 : local
-- CHECK-NEXT:   1474..1488 p4'length + 70 : local
-- CHECK-NEXT:   1474..1483 p4'length : local
-- CHECK-NEXT:   1486..1488 70 : local
-- CHECK-NEXT:   1509..1523 q3'length + 80 : local
-- CHECK-NEXT:   1509..1518 q3'length : local
-- CHECK-NEXT:   1521..1523 80 : local
-- CHECK-NEXT:   1544..1558 q4'length + 90 : global
-- CHECK-NEXT:   1544..1553 q4'length : global
-- CHECK-NEXT:   1556..1558 90 : local
-- CHECK-NEXT:   1579..1594 g1'length + 100 : global
-- CHECK-NEXT:   1579..1588 g1'length : global
-- CHECK-NEXT:   1591..1594 100 : local
-- CHECK-NEXT: t.vhd:1231..1240: error[DT0386]: this choice is only globally static, as the subtype of rc is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1261..1276: error[DT0386]: this choice is only globally static, as the subtype of rc4 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1297..1312: error[DT0386]: this choice is only globally static, as the subtype of rc6 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1369..1383: error[DT0386]: this choice is only globally static, as the subtype of p1 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1404..1418: error[DT0386]: this choice is only globally static, as the subtype of p2 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1439..1453: error[DT0386]: this choice is only globally static, as the subtype of p3 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1544..1558: error[DT0386]: this choice is only globally static, as the subtype of q4 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1579..1594: error[DT0386]: this choice is only globally static, as the subtype of g1 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity rcx is generic (g : natural := 3); end;
architecture a of rcx is
  type u2 is array (natural range <>) of bit_vector;
  type rr is record f : bit_vector; h : u2; end record;
  type ar is array (natural range <>) of rr;
  subtype ra is ar(0 to 1);
  subtype rc is ra(open)(f(3 downto 0), h(open));
  subtype rc4 is ra(open)(f(3 downto 0));
  subtype rc6 is ra(open)(f(3 downto 0), h(0 to 1));
  subtype rc7 is ra(open)(f(3 downto 0), h(0 to 1)(7 downto 0));
  subtype p1 is ar(0 to 1)(f(3 downto 0));
  subtype p2 is ar(0 to 1)(f(3 downto 0), h(open));
  subtype p3 is ar(0 to 1)(f(3 downto 0), h(0 to 1));
  subtype p4 is ar(0 to 1)(f(3 downto 0), h(0 to 1)(7 downto 0));
  subtype r1 is rr(f(3 downto 0), h(0 to 1)(7 downto 0));
  subtype r2 is rr(f(3 downto 0));
  type rq is record a : rr; b : bit; end record;
  subtype q1 is rq(a(f(3 downto 0), h(0 to 1)(7 downto 0)));
  subtype q2 is rq(a(f(3 downto 0)));
  type aq is array (natural range <>) of rq;
  subtype q3 is aq(0 to 1)(a(f(3 downto 0), h(0 to 1)(7 downto 0)));
  subtype q4 is aq(0 to 1)(a(f(3 downto 0), h(0 to 1)));
  subtype g1 is ar(0 to 1)(f(g downto 0), h(0 to 1)(7 downto 0));
begin
  process variable n : integer := 0; begin
    case n is
      when rc'length => null;
      when rc4'length + 10 => null;
      when rc6'length + 20 => null;
      when rc7'length + 30 => null;
      when p1'length + 40 => null;
      when p2'length + 50 => null;
      when p3'length + 60 => null;
      when p4'length + 70 => null;
      when q3'length + 80 => null;
      when q4'length + 90 => null;
      when g1'length + 100 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
