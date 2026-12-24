-- Aliases of every form of object name, over objects of every kind, with
-- and without a subtype indication, whose 'LENGTH, 'SUBTYPE'LENGTH and,
-- for arrays of arrays, 'ELEMENT'LENGTH are case choices (LRM 9.4.2,
-- 10.9). An alias whose subtype the classifier follows has the class of
-- that subtype (LRM 6.6.2); an alias it does not follow is globally static
-- as an attribute prefix, so its choices are reported. The aliases whose
-- subtype is locally static are not reported:
-- x2, x3, x8, x9, x20, x21, x32, x33, x44, x45, x63, x69: a slice of a
--   locally static range of an object whose element subtype is locally
--   static (LRM 8.5);
-- x18, x19, x30, x31: an element of a locally static record object, or
--   one its record constraint makes locally static (LRM 5.3.3, 8.3);
-- x61: a dereference of an access type whose designated subtype is
--   locally static (LRM 5.3.2.2, 5.4.1, 9.3.7);
-- x72, x73, x76, x77, x84, x85, x92, x93, x100, x101, x113, x117: an
--   indexed name of an object whose element subtype is locally static
--   (LRM 8.4);
-- x74, x75, x78, x79, x82, x83, x86, x87, x94, x95, x102, x103, x106,
--   x107, x115, x119: a slice of a locally static range of an element
--   whose own element is BIT (LRM 8.4, 8.5);
-- x126, x129: an external name with a locally static subtype indication
--   (LRM 8.7).
-- x6, x7, x42, x43 are aliases of a locally static object. An alias of a
-- dereference without a subtype indication (x54 to x70 and x108 to x118,
-- even numbers) is not classified as an attribute prefix and its choices
-- are not reported (#163). Every alias of a dereference, x54 to x71 and
-- x108 to x119, is an error at its name (DT0333), as a dereference is not
-- a static name (LRM 6.6.2 c, 8.1); each keeps its class.
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gen entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   356..357 3 : local
-- CHECK-NEXT:   generic gr : unknown subtype unknown
-- CHECK-NEXT:   372..385 (b => "0101") : local
-- CHECK-NEXT:   378..384 "0101" : local
-- CHECK-NEXT: work.gen(a) architecture t.vhd
-- CHECK-NEXT:   constant cg : global subtype global
-- CHECK-NEXT:   486..492 0 to g : global
-- CHECK-NEXT:   486..487 0 : local
-- CHECK-NEXT:   491..492 g : global
-- CHECK-NEXT:   494..504 3 downto 0 : local
-- CHECK-NEXT:   494..495 3 : local
-- CHECK-NEXT:   503..504 0 : local
-- CHECK-NEXT:   509..525 (others => x"0") : local
-- CHECK-NEXT:   520..524 x"0" : local
-- CHECK-NEXT:   constant cl : local subtype local
-- CHECK-NEXT:   546..552 0 to 1 : local
-- CHECK-NEXT:   546..547 0 : local
-- CHECK-NEXT:   551..552 1 : local
-- CHECK-NEXT:   554..564 3 downto 0 : local
-- CHECK-NEXT:   554..555 3 : local
-- CHECK-NEXT:   563..564 0 : local
-- CHECK-NEXT:   569..585 (others => x"0") : local
-- CHECK-NEXT:   580..584 x"0" : local
-- CHECK-NEXT:   constant ce : global subtype global
-- CHECK-NEXT:   606..612 0 to 1 : local
-- CHECK-NEXT:   606..607 0 : local
-- CHECK-NEXT:   611..612 1 : local
-- CHECK-NEXT:   614..624 g downto 0 : global
-- CHECK-NEXT:   614..615 g : global
-- CHECK-NEXT:   623..624 0 : local
-- CHECK-NEXT:   629..656 (others => (others => '0')) : local
-- CHECK-NEXT:   640..655 (others => '0') : local
-- CHECK-NEXT:   651..654 '0' : local
-- CHECK-NEXT:   constant cru : local subtype local
-- CHECK-NEXT:   683..701 (f => (0 => x"0")) : local
-- CHECK-NEXT:   689..700 (0 => x"0") : local
-- CHECK-NEXT:   690..691 0 : local
-- CHECK-NEXT:   695..699 x"0" : local
-- CHECK-NEXT:   constant crg : global subtype global
-- CHECK-NEXT:   728..750 (b => (0 to g => '0')) : global
-- CHECK-NEXT:   734..749 (0 to g => '0') : global
-- CHECK-NEXT:   735..741 0 to g : global
-- CHECK-NEXT:   735..736 0 : local
-- CHECK-NEXT:   740..741 g : global
-- CHECK-NEXT:   745..748 '0' : local
-- CHECK-NEXT:   773..779 0 to g : global
-- CHECK-NEXT:   773..774 0 : local
-- CHECK-NEXT:   778..779 g : global
-- CHECK-NEXT:   781..791 3 downto 0 : local
-- CHECK-NEXT:   781..782 3 : local
-- CHECK-NEXT:   790..791 0 : local
-- CHECK-NEXT:   816..822 0 to 1 : local
-- CHECK-NEXT:   816..817 0 : local
-- CHECK-NEXT:   821..822 1 : local
-- CHECK-NEXT:   824..834 3 downto 0 : local
-- CHECK-NEXT:   824..825 3 : local
-- CHECK-NEXT:   833..834 0 : local
-- CHECK-NEXT:   855..861 0 to 1 : local
-- CHECK-NEXT:   855..856 0 : local
-- CHECK-NEXT:   860..861 1 : local
-- CHECK-NEXT:   863..873 3 downto 0 : local
-- CHECK-NEXT:   863..864 3 : local
-- CHECK-NEXT:   872..873 0 : local
-- CHECK-NEXT:   type acu : subtype local
-- CHECK-NEXT:   type acl : subtype local
-- CHECK-NEXT:   925..931 0 to 1 : local
-- CHECK-NEXT:   925..926 0 : local
-- CHECK-NEXT:   930..931 1 : local
-- CHECK-NEXT:   933..943 3 downto 0 : local
-- CHECK-NEXT:   933..934 3 : local
-- CHECK-NEXT:   942..943 0 : local
-- CHECK-NEXT:   type acg : subtype local
-- CHECK-NEXT:   970..976 0 to g : global
-- CHECK-NEXT:   970..971 0 : local
-- CHECK-NEXT:   975..976 g : global
-- CHECK-NEXT:   978..988 3 downto 0 : local
-- CHECK-NEXT:   978..979 3 : local
-- CHECK-NEXT:   987..988 0 : local
-- CHECK-NEXT:   1035..1036 0 : local
-- CHECK-NEXT:   alias x0 : global subtype global
-- CHECK-NEXT:   1123..1125 cg : global
-- CHECK-NEXT:   alias x1 : global subtype global
-- CHECK-NEXT:   1148..1150 cg : global
-- CHECK-NEXT:   alias x2 : global subtype local
-- CHECK-NEXT:   1168..1178 cg(0 to 1) : global
-- CHECK-NEXT:   1168..1170 cg : global
-- CHECK-NEXT:   1171..1177 0 to 1 : local
-- CHECK-NEXT:   1171..1172 0 : local
-- CHECK-NEXT:   1176..1177 1 : local
-- CHECK-NEXT:   alias x3 : global subtype local
-- CHECK-NEXT:   1201..1211 cg(0 to 1) : global
-- CHECK-NEXT:   1201..1203 cg : global
-- CHECK-NEXT:   1204..1210 0 to 1 : local
-- CHECK-NEXT:   1204..1205 0 : local
-- CHECK-NEXT:   1209..1210 1 : local
-- CHECK-NEXT:   alias x4 : global subtype global
-- CHECK-NEXT:   1229..1239 cg(0 to g) : global
-- CHECK-NEXT:   1229..1231 cg : global
-- CHECK-NEXT:   1232..1238 0 to g : global
-- CHECK-NEXT:   1232..1233 0 : local
-- CHECK-NEXT:   1237..1238 g : global
-- CHECK-NEXT:   alias x5 : global subtype global
-- CHECK-NEXT:   1262..1272 cg(0 to g) : global
-- CHECK-NEXT:   1262..1264 cg : global
-- CHECK-NEXT:   1265..1271 0 to g : global
-- CHECK-NEXT:   1265..1266 0 : local
-- CHECK-NEXT:   1270..1271 g : global
-- CHECK-NEXT:   alias x6 : local subtype local
-- CHECK-NEXT:   1290..1292 cl : local
-- CHECK-NEXT:   alias x7 : local subtype local
-- CHECK-NEXT:   1315..1317 cl : local
-- CHECK-NEXT:   alias x8 : local subtype local
-- CHECK-NEXT:   1335..1345 cl(0 to 1) : local
-- CHECK-NEXT:   1335..1337 cl : local
-- CHECK-NEXT:   1338..1344 0 to 1 : local
-- CHECK-NEXT:   1338..1339 0 : local
-- CHECK-NEXT:   1343..1344 1 : local
-- CHECK-NEXT:   alias x9 : local subtype local
-- CHECK-NEXT:   1368..1378 cl(0 to 1) : local
-- CHECK-NEXT:   1368..1370 cl : local
-- CHECK-NEXT:   1371..1377 0 to 1 : local
-- CHECK-NEXT:   1371..1372 0 : local
-- CHECK-NEXT:   1376..1377 1 : local
-- CHECK-NEXT:   alias x10 : global subtype global
-- CHECK-NEXT:   1397..1407 cl(0 to g) : global
-- CHECK-NEXT:   1397..1399 cl : local
-- CHECK-NEXT:   1400..1406 0 to g : global
-- CHECK-NEXT:   1400..1401 0 : local
-- CHECK-NEXT:   1405..1406 g : global
-- CHECK-NEXT:   alias x11 : global subtype global
-- CHECK-NEXT:   1431..1441 cl(0 to g) : global
-- CHECK-NEXT:   1431..1433 cl : local
-- CHECK-NEXT:   1434..1440 0 to g : global
-- CHECK-NEXT:   1434..1435 0 : local
-- CHECK-NEXT:   1439..1440 g : global
-- CHECK-NEXT:   alias x12 : global subtype global
-- CHECK-NEXT:   1460..1462 ce : global
-- CHECK-NEXT:   alias x13 : global subtype global
-- CHECK-NEXT:   1486..1488 ce : global
-- CHECK-NEXT:   alias x14 : global subtype global
-- CHECK-NEXT:   1507..1517 ce(0 to 1) : global
-- CHECK-NEXT:   1507..1509 ce : global
-- CHECK-NEXT:   1510..1516 0 to 1 : local
-- CHECK-NEXT:   1510..1511 0 : local
-- CHECK-NEXT:   1515..1516 1 : local
-- CHECK-NEXT:   alias x15 : global subtype global
-- CHECK-NEXT:   1541..1551 ce(0 to 1) : global
-- CHECK-NEXT:   1541..1543 ce : global
-- CHECK-NEXT:   1544..1550 0 to 1 : local
-- CHECK-NEXT:   1544..1545 0 : local
-- CHECK-NEXT:   1549..1550 1 : local
-- CHECK-NEXT:   alias x16 : global subtype global
-- CHECK-NEXT:   1570..1580 ce(0 to g) : global
-- CHECK-NEXT:   1570..1572 ce : global
-- CHECK-NEXT:   1573..1579 0 to g : global
-- CHECK-NEXT:   1573..1574 0 : local
-- CHECK-NEXT:   1578..1579 g : global
-- CHECK-NEXT:   alias x17 : global subtype global
-- CHECK-NEXT:   1604..1614 ce(0 to g) : global
-- CHECK-NEXT:   1604..1606 ce : global
-- CHECK-NEXT:   1607..1613 0 to g : global
-- CHECK-NEXT:   1607..1608 0 : local
-- CHECK-NEXT:   1612..1613 g : global
-- CHECK-NEXT:   alias x18 : local subtype local
-- CHECK-NEXT:   1633..1638 cru.f : local
-- CHECK-NEXT:   1633..1636 cru : local
-- CHECK-NEXT:   alias x19 : local subtype local
-- CHECK-NEXT:   1662..1667 cru.f : local
-- CHECK-NEXT:   1662..1665 cru : local
-- CHECK-NEXT:   alias x20 : local subtype local
-- CHECK-NEXT:   1686..1699 cru.f(0 to 1) : local
-- CHECK-NEXT:   1686..1691 cru.f : local
-- CHECK-NEXT:   1686..1689 cru : local
-- CHECK-NEXT:   1692..1698 0 to 1 : local
-- CHECK-NEXT:   1692..1693 0 : local
-- CHECK-NEXT:   1697..1698 1 : local
-- CHECK-NEXT:   alias x21 : local subtype local
-- CHECK-NEXT:   1723..1736 cru.f(0 to 1) : local
-- CHECK-NEXT:   1723..1728 cru.f : local
-- CHECK-NEXT:   1723..1726 cru : local
-- CHECK-NEXT:   1729..1735 0 to 1 : local
-- CHECK-NEXT:   1729..1730 0 : local
-- CHECK-NEXT:   1734..1735 1 : local
-- CHECK-NEXT:   alias x22 : global subtype global
-- CHECK-NEXT:   1755..1768 cru.f(0 to g) : global
-- CHECK-NEXT:   1755..1760 cru.f : local
-- CHECK-NEXT:   1755..1758 cru : local
-- CHECK-NEXT:   1761..1767 0 to g : global
-- CHECK-NEXT:   1761..1762 0 : local
-- CHECK-NEXT:   1766..1767 g : global
-- CHECK-NEXT:   alias x23 : global subtype global
-- CHECK-NEXT:   1792..1805 cru.f(0 to g) : global
-- CHECK-NEXT:   1792..1797 cru.f : local
-- CHECK-NEXT:   1792..1795 cru : local
-- CHECK-NEXT:   1798..1804 0 to g : global
-- CHECK-NEXT:   1798..1799 0 : local
-- CHECK-NEXT:   1803..1804 g : global
-- CHECK-NEXT:   alias x24 : none subtype unknown
-- CHECK-NEXT:   1824..1828 sr.f : none
-- CHECK-NEXT:   1824..1826 sr : none
-- CHECK-NEXT:   alias x25 : none subtype unknown
-- CHECK-NEXT:   1852..1856 sr.f : none
-- CHECK-NEXT:   1852..1854 sr : none
-- CHECK-NEXT:   alias x26 : none subtype unknown
-- CHECK-NEXT:   1875..1887 sr.f(0 to 1) : none
-- CHECK-NEXT:   1875..1879 sr.f : none
-- CHECK-NEXT:   1875..1877 sr : none
-- CHECK-NEXT:   1880..1886 0 to 1 : local
-- CHECK-NEXT:   1880..1881 0 : local
-- CHECK-NEXT:   1885..1886 1 : local
-- CHECK-NEXT:   alias x27 : none subtype unknown
-- CHECK-NEXT:   1911..1923 sr.f(0 to 1) : none
-- CHECK-NEXT:   1911..1915 sr.f : none
-- CHECK-NEXT:   1911..1913 sr : none
-- CHECK-NEXT:   1916..1922 0 to 1 : local
-- CHECK-NEXT:   1916..1917 0 : local
-- CHECK-NEXT:   1921..1922 1 : local
-- CHECK-NEXT:   alias x28 : none subtype unknown
-- CHECK-NEXT:   1942..1954 sr.f(0 to g) : none
-- CHECK-NEXT:   1942..1946 sr.f : none
-- CHECK-NEXT:   1942..1944 sr : none
-- CHECK-NEXT:   1947..1953 0 to g : global
-- CHECK-NEXT:   1947..1948 0 : local
-- CHECK-NEXT:   1952..1953 g : global
-- CHECK-NEXT:   alias x29 : none subtype unknown
-- CHECK-NEXT:   1978..1990 sr.f(0 to g) : none
-- CHECK-NEXT:   1978..1982 sr.f : none
-- CHECK-NEXT:   1978..1980 sr : none
-- CHECK-NEXT:   1983..1989 0 to g : global
-- CHECK-NEXT:   1983..1984 0 : local
-- CHECK-NEXT:   1988..1989 g : global
-- CHECK-NEXT:   alias x30 : none subtype local
-- CHECK-NEXT:   2009..2013 sl.f : none
-- CHECK-NEXT:   2009..2011 sl : none
-- CHECK-NEXT:   alias x31 : none subtype local
-- CHECK-NEXT:   2037..2041 sl.f : none
-- CHECK-NEXT:   2037..2039 sl : none
-- CHECK-NEXT:   alias x32 : none subtype local
-- CHECK-NEXT:   2060..2072 sl.f(0 to 1) : none
-- CHECK-NEXT:   2060..2064 sl.f : none
-- CHECK-NEXT:   2060..2062 sl : none
-- CHECK-NEXT:   2065..2071 0 to 1 : local
-- CHECK-NEXT:   2065..2066 0 : local
-- CHECK-NEXT:   2070..2071 1 : local
-- CHECK-NEXT:   alias x33 : none subtype local
-- CHECK-NEXT:   2096..2108 sl.f(0 to 1) : none
-- CHECK-NEXT:   2096..2100 sl.f : none
-- CHECK-NEXT:   2096..2098 sl : none
-- CHECK-NEXT:   2101..2107 0 to 1 : local
-- CHECK-NEXT:   2101..2102 0 : local
-- CHECK-NEXT:   2106..2107 1 : local
-- CHECK-NEXT:   alias x34 : none subtype global
-- CHECK-NEXT:   2127..2139 sl.f(0 to g) : none
-- CHECK-NEXT:   2127..2131 sl.f : none
-- CHECK-NEXT:   2127..2129 sl : none
-- CHECK-NEXT:   2132..2138 0 to g : global
-- CHECK-NEXT:   2132..2133 0 : local
-- CHECK-NEXT:   2137..2138 g : global
-- CHECK-NEXT:   alias x35 : none subtype global
-- CHECK-NEXT:   2163..2175 sl.f(0 to g) : none
-- CHECK-NEXT:   2163..2167 sl.f : none
-- CHECK-NEXT:   2163..2165 sl : none
-- CHECK-NEXT:   2168..2174 0 to g : global
-- CHECK-NEXT:   2168..2169 0 : local
-- CHECK-NEXT:   2173..2174 g : global
-- CHECK-NEXT:   alias x36 : none subtype unknown
-- CHECK-NEXT:   2194..2198 pr.f : none
-- CHECK-NEXT:   2194..2196 pr : none
-- CHECK-NEXT:   alias x37 : none subtype unknown
-- CHECK-NEXT:   2222..2226 pr.f : none
-- CHECK-NEXT:   2222..2224 pr : none
-- CHECK-NEXT:   alias x38 : none subtype unknown
-- CHECK-NEXT:   2245..2257 pr.f(0 to 1) : none
-- CHECK-NEXT:   2245..2249 pr.f : none
-- CHECK-NEXT:   2245..2247 pr : none
-- CHECK-NEXT:   2250..2256 0 to 1 : local
-- CHECK-NEXT:   2250..2251 0 : local
-- CHECK-NEXT:   2255..2256 1 : local
-- CHECK-NEXT:   alias x39 : none subtype unknown
-- CHECK-NEXT:   2281..2293 pr.f(0 to 1) : none
-- CHECK-NEXT:   2281..2285 pr.f : none
-- CHECK-NEXT:   2281..2283 pr : none
-- CHECK-NEXT:   2286..2292 0 to 1 : local
-- CHECK-NEXT:   2286..2287 0 : local
-- CHECK-NEXT:   2291..2292 1 : local
-- CHECK-NEXT:   alias x40 : none subtype unknown
-- CHECK-NEXT:   2312..2324 pr.f(0 to g) : none
-- CHECK-NEXT:   2312..2316 pr.f : none
-- CHECK-NEXT:   2312..2314 pr : none
-- CHECK-NEXT:   2317..2323 0 to g : global
-- CHECK-NEXT:   2317..2318 0 : local
-- CHECK-NEXT:   2322..2323 g : global
-- CHECK-NEXT:   alias x41 : none subtype unknown
-- CHECK-NEXT:   2348..2360 pr.f(0 to g) : none
-- CHECK-NEXT:   2348..2352 pr.f : none
-- CHECK-NEXT:   2348..2350 pr : none
-- CHECK-NEXT:   2353..2359 0 to g : global
-- CHECK-NEXT:   2353..2354 0 : local
-- CHECK-NEXT:   2358..2359 g : global
-- CHECK-NEXT:   alias x42 : none subtype local
-- CHECK-NEXT:   2379..2381 su : none
-- CHECK-NEXT:   alias x43 : none subtype local
-- CHECK-NEXT:   2405..2407 su : none
-- CHECK-NEXT:   alias x44 : none subtype local
-- CHECK-NEXT:   2426..2436 su(0 to 1) : none
-- CHECK-NEXT:   2426..2428 su : none
-- CHECK-NEXT:   2429..2435 0 to 1 : local
-- CHECK-NEXT:   2429..2430 0 : local
-- CHECK-NEXT:   2434..2435 1 : local
-- CHECK-NEXT:   alias x45 : none subtype local
-- CHECK-NEXT:   2460..2470 su(0 to 1) : none
-- CHECK-NEXT:   2460..2462 su : none
-- CHECK-NEXT:   2463..2469 0 to 1 : local
-- CHECK-NEXT:   2463..2464 0 : local
-- CHECK-NEXT:   2468..2469 1 : local
-- CHECK-NEXT:   alias x46 : none subtype global
-- CHECK-NEXT:   2489..2499 su(0 to g) : none
-- CHECK-NEXT:   2489..2491 su : none
-- CHECK-NEXT:   2492..2498 0 to g : global
-- CHECK-NEXT:   2492..2493 0 : local
-- CHECK-NEXT:   2497..2498 g : global
-- CHECK-NEXT:   alias x47 : none subtype global
-- CHECK-NEXT:   2523..2533 su(0 to g) : none
-- CHECK-NEXT:   2523..2525 su : none
-- CHECK-NEXT:   2526..2532 0 to g : global
-- CHECK-NEXT:   2526..2527 0 : local
-- CHECK-NEXT:   2531..2532 g : global
-- CHECK-NEXT:   alias x48 : none subtype unknown
-- CHECK-NEXT:   2552..2554 pu : none
-- CHECK-NEXT:   alias x49 : none subtype unknown
-- CHECK-NEXT:   2578..2580 pu : none
-- CHECK-NEXT:   alias x50 : none subtype unknown
-- CHECK-NEXT:   2599..2609 pu(0 to 1) : none
-- CHECK-NEXT:   2599..2601 pu : none
-- CHECK-NEXT:   2602..2608 0 to 1 : local
-- CHECK-NEXT:   2602..2603 0 : local
-- CHECK-NEXT:   2607..2608 1 : local
-- CHECK-NEXT:   alias x51 : none subtype unknown
-- CHECK-NEXT:   2633..2643 pu(0 to 1) : none
-- CHECK-NEXT:   2633..2635 pu : none
-- CHECK-NEXT:   2636..2642 0 to 1 : local
-- CHECK-NEXT:   2636..2637 0 : local
-- CHECK-NEXT:   2641..2642 1 : local
-- CHECK-NEXT:   alias x52 : none subtype unknown
-- CHECK-NEXT:   2662..2672 pu(0 to g) : none
-- CHECK-NEXT:   2662..2664 pu : none
-- CHECK-NEXT:   2665..2671 0 to g : global
-- CHECK-NEXT:   2665..2666 0 : local
-- CHECK-NEXT:   2670..2671 g : global
-- CHECK-NEXT:   alias x53 : none subtype unknown
-- CHECK-NEXT:   2696..2706 pu(0 to g) : none
-- CHECK-NEXT:   2696..2698 pu : none
-- CHECK-NEXT:   2699..2705 0 to g : global
-- CHECK-NEXT:   2699..2700 0 : local
-- CHECK-NEXT:   2704..2705 g : global
-- CHECK-NEXT:   alias x55 : none subtype unknown
-- CHECK-NEXT:   2755..2761 vu.all : none
-- CHECK-NEXT:   2755..2757 vu : none
-- CHECK-NEXT:   alias x57 : none subtype unknown
-- CHECK-NEXT:   2818..2832 vu.all(0 to 1) : none
-- CHECK-NEXT:   2818..2824 vu.all : none
-- CHECK-NEXT:   2818..2820 vu : none
-- CHECK-NEXT:   2825..2831 0 to 1 : local
-- CHECK-NEXT:   2825..2826 0 : local
-- CHECK-NEXT:   2830..2831 1 : local
-- CHECK-NEXT:   alias x59 : none subtype unknown
-- CHECK-NEXT:   2889..2903 vu.all(0 to g) : none
-- CHECK-NEXT:   2889..2895 vu.all : none
-- CHECK-NEXT:   2889..2891 vu : none
-- CHECK-NEXT:   2896..2902 0 to g : global
-- CHECK-NEXT:   2896..2897 0 : local
-- CHECK-NEXT:   2901..2902 g : global
-- CHECK-NEXT:   alias x61 : none subtype local
-- CHECK-NEXT:   2952..2958 vl.all : none
-- CHECK-NEXT:   2952..2954 vl : none
-- CHECK-NEXT:   alias x63 : none subtype local
-- CHECK-NEXT:   3015..3029 vl.all(0 to 1) : none
-- CHECK-NEXT:   3015..3021 vl.all : none
-- CHECK-NEXT:   3015..3017 vl : none
-- CHECK-NEXT:   3022..3028 0 to 1 : local
-- CHECK-NEXT:   3022..3023 0 : local
-- CHECK-NEXT:   3027..3028 1 : local
-- CHECK-NEXT:   alias x65 : none subtype global
-- CHECK-NEXT:   3086..3100 vl.all(0 to g) : none
-- CHECK-NEXT:   3086..3092 vl.all : none
-- CHECK-NEXT:   3086..3088 vl : none
-- CHECK-NEXT:   3093..3099 0 to g : global
-- CHECK-NEXT:   3093..3094 0 : local
-- CHECK-NEXT:   3098..3099 g : global
-- CHECK-NEXT:   alias x67 : none subtype global
-- CHECK-NEXT:   3149..3155 vg.all : none
-- CHECK-NEXT:   3149..3151 vg : none
-- CHECK-NEXT:   alias x69 : none subtype local
-- CHECK-NEXT:   3212..3226 vg.all(0 to 1) : none
-- CHECK-NEXT:   3212..3218 vg.all : none
-- CHECK-NEXT:   3212..3214 vg : none
-- CHECK-NEXT:   3219..3225 0 to 1 : local
-- CHECK-NEXT:   3219..3220 0 : local
-- CHECK-NEXT:   3224..3225 1 : local
-- CHECK-NEXT:   alias x71 : none subtype global
-- CHECK-NEXT:   3283..3297 vg.all(0 to g) : none
-- CHECK-NEXT:   3283..3289 vg.all : none
-- CHECK-NEXT:   3283..3285 vg : none
-- CHECK-NEXT:   3290..3296 0 to g : global
-- CHECK-NEXT:   3290..3291 0 : local
-- CHECK-NEXT:   3295..3296 g : global
-- CHECK-NEXT:   alias x72 : global subtype local
-- CHECK-NEXT:   3316..3321 cg(1) : global
-- CHECK-NEXT:   3316..3318 cg : global
-- CHECK-NEXT:   3319..3320 1 : local
-- CHECK-NEXT:   alias x73 : global subtype local
-- CHECK-NEXT:   3353..3358 cg(1) : global
-- CHECK-NEXT:   3353..3355 cg : global
-- CHECK-NEXT:   3356..3357 1 : local
-- CHECK-NEXT:   alias x74 : global subtype local
-- CHECK-NEXT:   3377..3390 cg(1)(0 to 1) : global
-- CHECK-NEXT:   3377..3382 cg(1) : global
-- CHECK-NEXT:   3377..3379 cg : global
-- CHECK-NEXT:   3380..3381 1 : local
-- CHECK-NEXT:   3383..3389 0 to 1 : local
-- CHECK-NEXT:   3383..3384 0 : local
-- CHECK-NEXT:   3388..3389 1 : local
-- CHECK-NEXT:   alias x75 : global subtype local
-- CHECK-NEXT:   3422..3435 cg(1)(0 to 1) : global
-- CHECK-NEXT:   3422..3427 cg(1) : global
-- CHECK-NEXT:   3422..3424 cg : global
-- CHECK-NEXT:   3425..3426 1 : local
-- CHECK-NEXT:   3428..3434 0 to 1 : local
-- CHECK-NEXT:   3428..3429 0 : local
-- CHECK-NEXT:   3433..3434 1 : local
-- CHECK-NEXT:   alias x76 : local subtype local
-- CHECK-NEXT:   3454..3459 cl(1) : local
-- CHECK-NEXT:   3454..3456 cl : local
-- CHECK-NEXT:   3457..3458 1 : local
-- CHECK-NEXT:   alias x77 : local subtype local
-- CHECK-NEXT:   3491..3496 cl(1) : local
-- CHECK-NEXT:   3491..3493 cl : local
-- CHECK-NEXT:   3494..3495 1 : local
-- CHECK-NEXT:   alias x78 : local subtype local
-- CHECK-NEXT:   3515..3528 cl(1)(0 to 1) : local
-- CHECK-NEXT:   3515..3520 cl(1) : local
-- CHECK-NEXT:   3515..3517 cl : local
-- CHECK-NEXT:   3518..3519 1 : local
-- CHECK-NEXT:   3521..3527 0 to 1 : local
-- CHECK-NEXT:   3521..3522 0 : local
-- CHECK-NEXT:   3526..3527 1 : local
-- CHECK-NEXT:   alias x79 : local subtype local
-- CHECK-NEXT:   3560..3573 cl(1)(0 to 1) : local
-- CHECK-NEXT:   3560..3565 cl(1) : local
-- CHECK-NEXT:   3560..3562 cl : local
-- CHECK-NEXT:   3563..3564 1 : local
-- CHECK-NEXT:   3566..3572 0 to 1 : local
-- CHECK-NEXT:   3566..3567 0 : local
-- CHECK-NEXT:   3571..3572 1 : local
-- CHECK-NEXT:   alias x80 : global subtype global
-- CHECK-NEXT:   3592..3597 ce(1) : global
-- CHECK-NEXT:   3592..3594 ce : global
-- CHECK-NEXT:   3595..3596 1 : local
-- CHECK-NEXT:   alias x81 : global subtype global
-- CHECK-NEXT:   3629..3634 ce(1) : global
-- CHECK-NEXT:   3629..3631 ce : global
-- CHECK-NEXT:   3632..3633 1 : local
-- CHECK-NEXT:   alias x82 : global subtype local
-- CHECK-NEXT:   3653..3666 ce(1)(0 to 1) : global
-- CHECK-NEXT:   3653..3658 ce(1) : global
-- CHECK-NEXT:   3653..3655 ce : global
-- CHECK-NEXT:   3656..3657 1 : local
-- CHECK-NEXT:   3659..3665 0 to 1 : local
-- CHECK-NEXT:   3659..3660 0 : local
-- CHECK-NEXT:   3664..3665 1 : local
-- CHECK-NEXT:   alias x83 : global subtype local
-- CHECK-NEXT:   3698..3711 ce(1)(0 to 1) : global
-- CHECK-NEXT:   3698..3703 ce(1) : global
-- CHECK-NEXT:   3698..3700 ce : global
-- CHECK-NEXT:   3701..3702 1 : local
-- CHECK-NEXT:   3704..3710 0 to 1 : local
-- CHECK-NEXT:   3704..3705 0 : local
-- CHECK-NEXT:   3709..3710 1 : local
-- CHECK-NEXT:   alias x84 : local subtype local
-- CHECK-NEXT:   3730..3738 cru.f(1) : local
-- CHECK-NEXT:   3730..3735 cru.f : local
-- CHECK-NEXT:   3730..3733 cru : local
-- CHECK-NEXT:   3736..3737 1 : local
-- CHECK-NEXT:   alias x85 : local subtype local
-- CHECK-NEXT:   3770..3778 cru.f(1) : local
-- CHECK-NEXT:   3770..3775 cru.f : local
-- CHECK-NEXT:   3770..3773 cru : local
-- CHECK-NEXT:   3776..3777 1 : local
-- CHECK-NEXT:   alias x86 : local subtype local
-- CHECK-NEXT:   3797..3813 cru.f(1)(0 to 1) : local
-- CHECK-NEXT:   3797..3805 cru.f(1) : local
-- CHECK-NEXT:   3797..3802 cru.f : local
-- CHECK-NEXT:   3797..3800 cru : local
-- CHECK-NEXT:   3803..3804 1 : local
-- CHECK-NEXT:   3806..3812 0 to 1 : local
-- CHECK-NEXT:   3806..3807 0 : local
-- CHECK-NEXT:   3811..3812 1 : local
-- CHECK-NEXT:   alias x87 : local subtype local
-- CHECK-NEXT:   3845..3861 cru.f(1)(0 to 1) : local
-- CHECK-NEXT:   3845..3853 cru.f(1) : local
-- CHECK-NEXT:   3845..3850 cru.f : local
-- CHECK-NEXT:   3845..3848 cru : local
-- CHECK-NEXT:   3851..3852 1 : local
-- CHECK-NEXT:   3854..3860 0 to 1 : local
-- CHECK-NEXT:   3854..3855 0 : local
-- CHECK-NEXT:   3859..3860 1 : local
-- CHECK-NEXT:   alias x88 : none subtype unknown
-- CHECK-NEXT:   3880..3887 sr.f(1) : none
-- CHECK-NEXT:   3880..3884 sr.f : none
-- CHECK-NEXT:   3880..3882 sr : none
-- CHECK-NEXT:   3885..3886 1 : local
-- CHECK-NEXT:   alias x89 : none subtype unknown
-- CHECK-NEXT:   3919..3926 sr.f(1) : none
-- CHECK-NEXT:   3919..3923 sr.f : none
-- CHECK-NEXT:   3919..3921 sr : none
-- CHECK-NEXT:   3924..3925 1 : local
-- CHECK-NEXT:   alias x90 : none subtype unknown
-- CHECK-NEXT:   3945..3960 sr.f(1)(0 to 1) : none
-- CHECK-NEXT:   3945..3952 sr.f(1) : none
-- CHECK-NEXT:   3945..3949 sr.f : none
-- CHECK-NEXT:   3945..3947 sr : none
-- CHECK-NEXT:   3950..3951 1 : local
-- CHECK-NEXT:   3953..3959 0 to 1 : local
-- CHECK-NEXT:   3953..3954 0 : local
-- CHECK-NEXT:   3958..3959 1 : local
-- CHECK-NEXT:   alias x91 : none subtype unknown
-- CHECK-NEXT:   3992..4007 sr.f(1)(0 to 1) : none
-- CHECK-NEXT:   3992..3999 sr.f(1) : none
-- CHECK-NEXT:   3992..3996 sr.f : none
-- CHECK-NEXT:   3992..3994 sr : none
-- CHECK-NEXT:   3997..3998 1 : local
-- CHECK-NEXT:   4000..4006 0 to 1 : local
-- CHECK-NEXT:   4000..4001 0 : local
-- CHECK-NEXT:   4005..4006 1 : local
-- CHECK-NEXT:   alias x92 : none subtype local
-- CHECK-NEXT:   4026..4033 sl.f(1) : none
-- CHECK-NEXT:   4026..4030 sl.f : none
-- CHECK-NEXT:   4026..4028 sl : none
-- CHECK-NEXT:   4031..4032 1 : local
-- CHECK-NEXT:   alias x93 : none subtype local
-- CHECK-NEXT:   4065..4072 sl.f(1) : none
-- CHECK-NEXT:   4065..4069 sl.f : none
-- CHECK-NEXT:   4065..4067 sl : none
-- CHECK-NEXT:   4070..4071 1 : local
-- CHECK-NEXT:   alias x94 : none subtype local
-- CHECK-NEXT:   4091..4106 sl.f(1)(0 to 1) : none
-- CHECK-NEXT:   4091..4098 sl.f(1) : none
-- CHECK-NEXT:   4091..4095 sl.f : none
-- CHECK-NEXT:   4091..4093 sl : none
-- CHECK-NEXT:   4096..4097 1 : local
-- CHECK-NEXT:   4099..4105 0 to 1 : local
-- CHECK-NEXT:   4099..4100 0 : local
-- CHECK-NEXT:   4104..4105 1 : local
-- CHECK-NEXT:   alias x95 : none subtype local
-- CHECK-NEXT:   4138..4153 sl.f(1)(0 to 1) : none
-- CHECK-NEXT:   4138..4145 sl.f(1) : none
-- CHECK-NEXT:   4138..4142 sl.f : none
-- CHECK-NEXT:   4138..4140 sl : none
-- CHECK-NEXT:   4143..4144 1 : local
-- CHECK-NEXT:   4146..4152 0 to 1 : local
-- CHECK-NEXT:   4146..4147 0 : local
-- CHECK-NEXT:   4151..4152 1 : local
-- CHECK-NEXT:   alias x96 : none subtype unknown
-- CHECK-NEXT:   4172..4179 pr.f(1) : none
-- CHECK-NEXT:   4172..4176 pr.f : none
-- CHECK-NEXT:   4172..4174 pr : none
-- CHECK-NEXT:   4177..4178 1 : local
-- CHECK-NEXT:   alias x97 : none subtype unknown
-- CHECK-NEXT:   4211..4218 pr.f(1) : none
-- CHECK-NEXT:   4211..4215 pr.f : none
-- CHECK-NEXT:   4211..4213 pr : none
-- CHECK-NEXT:   4216..4217 1 : local
-- CHECK-NEXT:   alias x98 : none subtype unknown
-- CHECK-NEXT:   4237..4252 pr.f(1)(0 to 1) : none
-- CHECK-NEXT:   4237..4244 pr.f(1) : none
-- CHECK-NEXT:   4237..4241 pr.f : none
-- CHECK-NEXT:   4237..4239 pr : none
-- CHECK-NEXT:   4242..4243 1 : local
-- CHECK-NEXT:   4245..4251 0 to 1 : local
-- CHECK-NEXT:   4245..4246 0 : local
-- CHECK-NEXT:   4250..4251 1 : local
-- CHECK-NEXT:   alias x99 : none subtype unknown
-- CHECK-NEXT:   4284..4299 pr.f(1)(0 to 1) : none
-- CHECK-NEXT:   4284..4291 pr.f(1) : none
-- CHECK-NEXT:   4284..4288 pr.f : none
-- CHECK-NEXT:   4284..4286 pr : none
-- CHECK-NEXT:   4289..4290 1 : local
-- CHECK-NEXT:   4292..4298 0 to 1 : local
-- CHECK-NEXT:   4292..4293 0 : local
-- CHECK-NEXT:   4297..4298 1 : local
-- CHECK-NEXT:   alias x100 : none subtype local
-- CHECK-NEXT:   4319..4324 su(1) : none
-- CHECK-NEXT:   4319..4321 su : none
-- CHECK-NEXT:   4322..4323 1 : local
-- CHECK-NEXT:   alias x101 : none subtype local
-- CHECK-NEXT:   4357..4362 su(1) : none
-- CHECK-NEXT:   4357..4359 su : none
-- CHECK-NEXT:   4360..4361 1 : local
-- CHECK-NEXT:   alias x102 : none subtype local
-- CHECK-NEXT:   4382..4395 su(1)(0 to 1) : none
-- CHECK-NEXT:   4382..4387 su(1) : none
-- CHECK-NEXT:   4382..4384 su : none
-- CHECK-NEXT:   4385..4386 1 : local
-- CHECK-NEXT:   4388..4394 0 to 1 : local
-- CHECK-NEXT:   4388..4389 0 : local
-- CHECK-NEXT:   4393..4394 1 : local
-- CHECK-NEXT:   alias x103 : none subtype local
-- CHECK-NEXT:   4428..4441 su(1)(0 to 1) : none
-- CHECK-NEXT:   4428..4433 su(1) : none
-- CHECK-NEXT:   4428..4430 su : none
-- CHECK-NEXT:   4431..4432 1 : local
-- CHECK-NEXT:   4434..4440 0 to 1 : local
-- CHECK-NEXT:   4434..4435 0 : local
-- CHECK-NEXT:   4439..4440 1 : local
-- CHECK-NEXT:   alias x104 : none subtype unknown
-- CHECK-NEXT:   4461..4466 pu(1) : none
-- CHECK-NEXT:   4461..4463 pu : none
-- CHECK-NEXT:   4464..4465 1 : local
-- CHECK-NEXT:   alias x105 : none subtype unknown
-- CHECK-NEXT:   4499..4504 pu(1) : none
-- CHECK-NEXT:   4499..4501 pu : none
-- CHECK-NEXT:   4502..4503 1 : local
-- CHECK-NEXT:   alias x106 : none subtype local
-- CHECK-NEXT:   4524..4537 pu(1)(0 to 1) : none
-- CHECK-NEXT:   4524..4529 pu(1) : none
-- CHECK-NEXT:   4524..4526 pu : none
-- CHECK-NEXT:   4527..4528 1 : local
-- CHECK-NEXT:   4530..4536 0 to 1 : local
-- CHECK-NEXT:   4530..4531 0 : local
-- CHECK-NEXT:   4535..4536 1 : local
-- CHECK-NEXT:   alias x107 : none subtype local
-- CHECK-NEXT:   4570..4583 pu(1)(0 to 1) : none
-- CHECK-NEXT:   4570..4575 pu(1) : none
-- CHECK-NEXT:   4570..4572 pu : none
-- CHECK-NEXT:   4573..4574 1 : local
-- CHECK-NEXT:   4576..4582 0 to 1 : local
-- CHECK-NEXT:   4576..4577 0 : local
-- CHECK-NEXT:   4581..4582 1 : local
-- CHECK-NEXT:   alias x109 : none subtype unknown
-- CHECK-NEXT:   4645..4654 vu.all(1) : none
-- CHECK-NEXT:   4645..4651 vu.all : none
-- CHECK-NEXT:   4645..4647 vu : none
-- CHECK-NEXT:   4652..4653 1 : local
-- CHECK-NEXT:   alias x111 : none subtype unknown
-- CHECK-NEXT:   4724..4741 vu.all(1)(0 to 1) : none
-- CHECK-NEXT:   4724..4733 vu.all(1) : none
-- CHECK-NEXT:   4724..4730 vu.all : none
-- CHECK-NEXT:   4724..4726 vu : none
-- CHECK-NEXT:   4731..4732 1 : local
-- CHECK-NEXT:   4734..4740 0 to 1 : local
-- CHECK-NEXT:   4734..4735 0 : local
-- CHECK-NEXT:   4739..4740 1 : local
-- CHECK-NEXT:   alias x113 : none subtype local
-- CHECK-NEXT:   4803..4812 vl.all(1) : none
-- CHECK-NEXT:   4803..4809 vl.all : none
-- CHECK-NEXT:   4803..4805 vl : none
-- CHECK-NEXT:   4810..4811 1 : local
-- CHECK-NEXT:   alias x115 : none subtype local
-- CHECK-NEXT:   4882..4899 vl.all(1)(0 to 1) : none
-- CHECK-NEXT:   4882..4891 vl.all(1) : none
-- CHECK-NEXT:   4882..4888 vl.all : none
-- CHECK-NEXT:   4882..4884 vl : none
-- CHECK-NEXT:   4889..4890 1 : local
-- CHECK-NEXT:   4892..4898 0 to 1 : local
-- CHECK-NEXT:   4892..4893 0 : local
-- CHECK-NEXT:   4897..4898 1 : local
-- CHECK-NEXT:   alias x117 : none subtype local
-- CHECK-NEXT:   4961..4970 vg.all(1) : none
-- CHECK-NEXT:   4961..4967 vg.all : none
-- CHECK-NEXT:   4961..4963 vg : none
-- CHECK-NEXT:   4968..4969 1 : local
-- CHECK-NEXT:   alias x119 : none subtype local
-- CHECK-NEXT:   5040..5057 vg.all(1)(0 to 1) : none
-- CHECK-NEXT:   5040..5049 vg.all(1) : none
-- CHECK-NEXT:   5040..5046 vg.all : none
-- CHECK-NEXT:   5040..5042 vg : none
-- CHECK-NEXT:   5047..5048 1 : local
-- CHECK-NEXT:   5050..5056 0 to 1 : local
-- CHECK-NEXT:   5050..5051 0 : local
-- CHECK-NEXT:   5055..5056 1 : local
-- CHECK-NEXT:   alias x120 : none subtype unknown
-- CHECK-NEXT:   5077..5081 pb.b : none
-- CHECK-NEXT:   5077..5079 pb : none
-- CHECK-NEXT:   alias x121 : none subtype unknown
-- CHECK-NEXT:   5114..5118 pb.b : none
-- CHECK-NEXT:   5114..5116 pb : none
-- CHECK-NEXT:   alias x122 : unknown subtype unknown
-- CHECK-NEXT:   5138..5142 gr.b : unknown
-- CHECK-NEXT:   5138..5140 gr : unknown
-- CHECK-NEXT:   alias x123 : unknown subtype unknown
-- CHECK-NEXT:   5175..5179 gr.b : unknown
-- CHECK-NEXT:   5175..5177 gr : unknown
-- CHECK-NEXT:   alias x124 : global subtype unknown
-- CHECK-NEXT:   5199..5204 crg.b : global
-- CHECK-NEXT:   5199..5202 crg : global
-- CHECK-NEXT:   alias x125 : global subtype unknown
-- CHECK-NEXT:   5237..5242 crg.b : global
-- CHECK-NEXT:   5237..5240 crg : global
-- CHECK-NEXT:   alias x126 : unknown subtype local
-- CHECK-NEXT:   5262..5305 <<signal .gen.su : uu(0 to 1)(3 downto 0)>> : unknown
-- CHECK-NEXT:   alias x127 : unknown subtype global
-- CHECK-NEXT:   5325..5368 <<signal .gen.su : uu(0 to g)(3 downto 0)>> : unknown
-- CHECK-NEXT:   alias x128 : unknown subtype unknown
-- CHECK-NEXT:   5388..5411 <<signal .gen.su : uu>> : unknown
-- CHECK-NEXT:   alias x129 : unknown subtype local
-- CHECK-NEXT:   5431..5473 <<signal .gen.q : bit_vector(3 downto 0)>> : unknown
-- CHECK-NEXT:   alias x130 : unknown subtype global
-- CHECK-NEXT:   5493..5535 <<signal .gen.q : bit_vector(g downto 0)>> : unknown
-- CHECK-NEXT:   alias x131 : unknown subtype global
-- CHECK-NEXT:   5555..5601 <<signal .gen.q : bit_vector(g - 1 downto 0)>> : unknown
-- CHECK-NEXT:   alias x132 : unknown subtype global
-- CHECK-NEXT:   5621..5667 <<signal .gen.q : bit_vector(fn(g) downto 0)>> : unknown
-- CHECK-NEXT:   alias x133 : unknown subtype global
-- CHECK-NEXT:   5687..5733 <<signal .gen.q : bit_vector(fn(3) downto 0)>> : unknown
-- CHECK-NEXT:   alias x134 : unknown subtype global
-- CHECK-NEXT:   5753..5804 <<signal .gen.q : bit_vector(integer(g) downto 0)>> : unknown
-- CHECK-NEXT:   alias x135 : unknown subtype unknown
-- CHECK-NEXT:   5824..5875 <<signal .gen.q : bit_vector(crg.b'high downto 0)>> : unknown
-- CHECK-NEXT:   alias x136 : unknown subtype unknown
-- CHECK-NEXT:   5895..5925 <<signal .gen.q : bit_vector>> : unknown
-- CHECK-NEXT:   5944..5945 n : none
-- CHECK-NEXT:   5960..5973 x0'length + 0 : global
-- CHECK-NEXT:   5960..5969 x0'length : global
-- CHECK-NEXT:   5960..5962 x0 : global
-- CHECK-NEXT:   5972..5973 0 : local
-- CHECK-NEXT:   5994..6015 x0'subtype'length + 1 : global
-- CHECK-NEXT:   5994..6011 x0'subtype'length : global
-- CHECK-NEXT:   6014..6015 1 : local
-- CHECK-NEXT:   6036..6057 x0'element'length + 2 : local
-- CHECK-NEXT:   6036..6053 x0'element'length : local
-- CHECK-NEXT:   6056..6057 2 : local
-- CHECK-NEXT:   6078..6091 x1'length + 3 : global
-- CHECK-NEXT:   6078..6087 x1'length : global
-- CHECK-NEXT:   6078..6080 x1 : global
-- CHECK-NEXT:   6090..6091 3 : local
-- CHECK-NEXT:   6112..6133 x1'subtype'length + 4 : global
-- CHECK-NEXT:   6112..6129 x1'subtype'length : global
-- CHECK-NEXT:   6132..6133 4 : local
-- CHECK-NEXT:   6154..6175 x1'element'length + 5 : local
-- CHECK-NEXT:   6154..6171 x1'element'length : local
-- CHECK-NEXT:   6174..6175 5 : local
-- CHECK-NEXT:   6196..6209 x2'length + 6 : local
-- CHECK-NEXT:   6196..6205 x2'length : local
-- CHECK-NEXT:   6196..6198 x2 : global
-- CHECK-NEXT:   6208..6209 6 : local
-- CHECK-NEXT:   6230..6251 x2'subtype'length + 7 : local
-- CHECK-NEXT:   6230..6247 x2'subtype'length : local
-- CHECK-NEXT:   6250..6251 7 : local
-- CHECK-NEXT:   6272..6293 x2'element'length + 8 : local
-- CHECK-NEXT:   6272..6289 x2'element'length : local
-- CHECK-NEXT:   6292..6293 8 : local
-- CHECK-NEXT:   6314..6327 x3'length + 9 : local
-- CHECK-NEXT:   6314..6323 x3'length : local
-- CHECK-NEXT:   6314..6316 x3 : global
-- CHECK-NEXT:   6326..6327 9 : local
-- CHECK-NEXT:   6348..6370 x3'subtype'length + 10 : local
-- CHECK-NEXT:   6348..6365 x3'subtype'length : local
-- CHECK-NEXT:   6368..6370 10 : local
-- CHECK-NEXT:   6391..6413 x3'element'length + 11 : local
-- CHECK-NEXT:   6391..6408 x3'element'length : local
-- CHECK-NEXT:   6411..6413 11 : local
-- CHECK-NEXT:   6434..6448 x4'length + 12 : global
-- CHECK-NEXT:   6434..6443 x4'length : global
-- CHECK-NEXT:   6434..6436 x4 : global
-- CHECK-NEXT:   6446..6448 12 : local
-- CHECK-NEXT:   6469..6491 x4'subtype'length + 13 : global
-- CHECK-NEXT:   6469..6486 x4'subtype'length : global
-- CHECK-NEXT:   6489..6491 13 : local
-- CHECK-NEXT:   6512..6534 x4'element'length + 14 : local
-- CHECK-NEXT:   6512..6529 x4'element'length : local
-- CHECK-NEXT:   6532..6534 14 : local
-- CHECK-NEXT:   6555..6569 x5'length + 15 : global
-- CHECK-NEXT:   6555..6564 x5'length : global
-- CHECK-NEXT:   6555..6557 x5 : global
-- CHECK-NEXT:   6567..6569 15 : local
-- CHECK-NEXT:   6590..6612 x5'subtype'length + 16 : global
-- CHECK-NEXT:   6590..6607 x5'subtype'length : global
-- CHECK-NEXT:   6610..6612 16 : local
-- CHECK-NEXT:   6633..6655 x5'element'length + 17 : local
-- CHECK-NEXT:   6633..6650 x5'element'length : local
-- CHECK-NEXT:   6653..6655 17 : local
-- CHECK-NEXT:   6676..6690 x6'length + 18 : local
-- CHECK-NEXT:   6676..6685 x6'length : local
-- CHECK-NEXT:   6676..6678 x6 : local
-- CHECK-NEXT:   6688..6690 18 : local
-- CHECK-NEXT:   6711..6733 x6'subtype'length + 19 : local
-- CHECK-NEXT:   6711..6728 x6'subtype'length : local
-- CHECK-NEXT:   6731..6733 19 : local
-- CHECK-NEXT:   6754..6776 x6'element'length + 20 : local
-- CHECK-NEXT:   6754..6771 x6'element'length : local
-- CHECK-NEXT:   6774..6776 20 : local
-- CHECK-NEXT:   6797..6811 x7'length + 21 : local
-- CHECK-NEXT:   6797..6806 x7'length : local
-- CHECK-NEXT:   6797..6799 x7 : local
-- CHECK-NEXT:   6809..6811 21 : local
-- CHECK-NEXT:   6832..6854 x7'subtype'length + 22 : local
-- CHECK-NEXT:   6832..6849 x7'subtype'length : local
-- CHECK-NEXT:   6852..6854 22 : local
-- CHECK-NEXT:   6875..6897 x7'element'length + 23 : local
-- CHECK-NEXT:   6875..6892 x7'element'length : local
-- CHECK-NEXT:   6895..6897 23 : local
-- CHECK-NEXT:   6918..6932 x8'length + 24 : local
-- CHECK-NEXT:   6918..6927 x8'length : local
-- CHECK-NEXT:   6918..6920 x8 : local
-- CHECK-NEXT:   6930..6932 24 : local
-- CHECK-NEXT:   6953..6975 x8'subtype'length + 25 : local
-- CHECK-NEXT:   6953..6970 x8'subtype'length : local
-- CHECK-NEXT:   6973..6975 25 : local
-- CHECK-NEXT:   6996..7018 x8'element'length + 26 : local
-- CHECK-NEXT:   6996..7013 x8'element'length : local
-- CHECK-NEXT:   7016..7018 26 : local
-- CHECK-NEXT:   7039..7053 x9'length + 27 : local
-- CHECK-NEXT:   7039..7048 x9'length : local
-- CHECK-NEXT:   7039..7041 x9 : local
-- CHECK-NEXT:   7051..7053 27 : local
-- CHECK-NEXT:   7074..7096 x9'subtype'length + 28 : local
-- CHECK-NEXT:   7074..7091 x9'subtype'length : local
-- CHECK-NEXT:   7094..7096 28 : local
-- CHECK-NEXT:   7117..7139 x9'element'length + 29 : local
-- CHECK-NEXT:   7117..7134 x9'element'length : local
-- CHECK-NEXT:   7137..7139 29 : local
-- CHECK-NEXT:   7160..7175 x10'length + 30 : global
-- CHECK-NEXT:   7160..7170 x10'length : global
-- CHECK-NEXT:   7160..7163 x10 : global
-- CHECK-NEXT:   7173..7175 30 : local
-- CHECK-NEXT:   7196..7219 x10'subtype'length + 31 : global
-- CHECK-NEXT:   7196..7214 x10'subtype'length : global
-- CHECK-NEXT:   7217..7219 31 : local
-- CHECK-NEXT:   7240..7263 x10'element'length + 32 : local
-- CHECK-NEXT:   7240..7258 x10'element'length : local
-- CHECK-NEXT:   7261..7263 32 : local
-- CHECK-NEXT:   7284..7299 x11'length + 33 : global
-- CHECK-NEXT:   7284..7294 x11'length : global
-- CHECK-NEXT:   7284..7287 x11 : global
-- CHECK-NEXT:   7297..7299 33 : local
-- CHECK-NEXT:   7320..7343 x11'subtype'length + 34 : global
-- CHECK-NEXT:   7320..7338 x11'subtype'length : global
-- CHECK-NEXT:   7341..7343 34 : local
-- CHECK-NEXT:   7364..7387 x11'element'length + 35 : local
-- CHECK-NEXT:   7364..7382 x11'element'length : local
-- CHECK-NEXT:   7385..7387 35 : local
-- CHECK-NEXT:   7408..7423 x12'length + 36 : global
-- CHECK-NEXT:   7408..7418 x12'length : global
-- CHECK-NEXT:   7408..7411 x12 : global
-- CHECK-NEXT:   7421..7423 36 : local
-- CHECK-NEXT:   7444..7467 x12'subtype'length + 37 : global
-- CHECK-NEXT:   7444..7462 x12'subtype'length : global
-- CHECK-NEXT:   7465..7467 37 : local
-- CHECK-NEXT:   7488..7511 x12'element'length + 38 : global
-- CHECK-NEXT:   7488..7506 x12'element'length : global
-- CHECK-NEXT:   7509..7511 38 : local
-- CHECK-NEXT:   7532..7547 x13'length + 39 : global
-- CHECK-NEXT:   7532..7542 x13'length : global
-- CHECK-NEXT:   7532..7535 x13 : global
-- CHECK-NEXT:   7545..7547 39 : local
-- CHECK-NEXT:   7568..7591 x13'subtype'length + 40 : global
-- CHECK-NEXT:   7568..7586 x13'subtype'length : global
-- CHECK-NEXT:   7589..7591 40 : local
-- CHECK-NEXT:   7612..7635 x13'element'length + 41 : global
-- CHECK-NEXT:   7612..7630 x13'element'length : global
-- CHECK-NEXT:   7633..7635 41 : local
-- CHECK-NEXT:   7656..7671 x14'length + 42 : global
-- CHECK-NEXT:   7656..7666 x14'length : global
-- CHECK-NEXT:   7656..7659 x14 : global
-- CHECK-NEXT:   7669..7671 42 : local
-- CHECK-NEXT:   7692..7715 x14'subtype'length + 43 : global
-- CHECK-NEXT:   7692..7710 x14'subtype'length : global
-- CHECK-NEXT:   7713..7715 43 : local
-- CHECK-NEXT:   7736..7759 x14'element'length + 44 : global
-- CHECK-NEXT:   7736..7754 x14'element'length : global
-- CHECK-NEXT:   7757..7759 44 : local
-- CHECK-NEXT:   7780..7795 x15'length + 45 : global
-- CHECK-NEXT:   7780..7790 x15'length : global
-- CHECK-NEXT:   7780..7783 x15 : global
-- CHECK-NEXT:   7793..7795 45 : local
-- CHECK-NEXT:   7816..7839 x15'subtype'length + 46 : global
-- CHECK-NEXT:   7816..7834 x15'subtype'length : global
-- CHECK-NEXT:   7837..7839 46 : local
-- CHECK-NEXT:   7860..7883 x15'element'length + 47 : global
-- CHECK-NEXT:   7860..7878 x15'element'length : global
-- CHECK-NEXT:   7881..7883 47 : local
-- CHECK-NEXT:   7904..7919 x16'length + 48 : global
-- CHECK-NEXT:   7904..7914 x16'length : global
-- CHECK-NEXT:   7904..7907 x16 : global
-- CHECK-NEXT:   7917..7919 48 : local
-- CHECK-NEXT:   7940..7963 x16'subtype'length + 49 : global
-- CHECK-NEXT:   7940..7958 x16'subtype'length : global
-- CHECK-NEXT:   7961..7963 49 : local
-- CHECK-NEXT:   7984..8007 x16'element'length + 50 : global
-- CHECK-NEXT:   7984..8002 x16'element'length : global
-- CHECK-NEXT:   8005..8007 50 : local
-- CHECK-NEXT:   8028..8043 x17'length + 51 : global
-- CHECK-NEXT:   8028..8038 x17'length : global
-- CHECK-NEXT:   8028..8031 x17 : global
-- CHECK-NEXT:   8041..8043 51 : local
-- CHECK-NEXT:   8064..8087 x17'subtype'length + 52 : global
-- CHECK-NEXT:   8064..8082 x17'subtype'length : global
-- CHECK-NEXT:   8085..8087 52 : local
-- CHECK-NEXT:   8108..8131 x17'element'length + 53 : global
-- CHECK-NEXT:   8108..8126 x17'element'length : global
-- CHECK-NEXT:   8129..8131 53 : local
-- CHECK-NEXT:   8152..8167 x18'length + 54 : local
-- CHECK-NEXT:   8152..8162 x18'length : local
-- CHECK-NEXT:   8152..8155 x18 : local
-- CHECK-NEXT:   8165..8167 54 : local
-- CHECK-NEXT:   8188..8211 x18'subtype'length + 55 : local
-- CHECK-NEXT:   8188..8206 x18'subtype'length : local
-- CHECK-NEXT:   8209..8211 55 : local
-- CHECK-NEXT:   8232..8255 x18'element'length + 56 : local
-- CHECK-NEXT:   8232..8250 x18'element'length : local
-- CHECK-NEXT:   8253..8255 56 : local
-- CHECK-NEXT:   8276..8291 x19'length + 57 : local
-- CHECK-NEXT:   8276..8286 x19'length : local
-- CHECK-NEXT:   8276..8279 x19 : local
-- CHECK-NEXT:   8289..8291 57 : local
-- CHECK-NEXT:   8312..8335 x19'subtype'length + 58 : local
-- CHECK-NEXT:   8312..8330 x19'subtype'length : local
-- CHECK-NEXT:   8333..8335 58 : local
-- CHECK-NEXT:   8356..8379 x19'element'length + 59 : local
-- CHECK-NEXT:   8356..8374 x19'element'length : local
-- CHECK-NEXT:   8377..8379 59 : local
-- CHECK-NEXT:   8400..8415 x20'length + 60 : local
-- CHECK-NEXT:   8400..8410 x20'length : local
-- CHECK-NEXT:   8400..8403 x20 : local
-- CHECK-NEXT:   8413..8415 60 : local
-- CHECK-NEXT:   8436..8459 x20'subtype'length + 61 : local
-- CHECK-NEXT:   8436..8454 x20'subtype'length : local
-- CHECK-NEXT:   8457..8459 61 : local
-- CHECK-NEXT:   8480..8503 x20'element'length + 62 : local
-- CHECK-NEXT:   8480..8498 x20'element'length : local
-- CHECK-NEXT:   8501..8503 62 : local
-- CHECK-NEXT:   8524..8539 x21'length + 63 : local
-- CHECK-NEXT:   8524..8534 x21'length : local
-- CHECK-NEXT:   8524..8527 x21 : local
-- CHECK-NEXT:   8537..8539 63 : local
-- CHECK-NEXT:   8560..8583 x21'subtype'length + 64 : local
-- CHECK-NEXT:   8560..8578 x21'subtype'length : local
-- CHECK-NEXT:   8581..8583 64 : local
-- CHECK-NEXT:   8604..8627 x21'element'length + 65 : local
-- CHECK-NEXT:   8604..8622 x21'element'length : local
-- CHECK-NEXT:   8625..8627 65 : local
-- CHECK-NEXT:   8648..8663 x22'length + 66 : global
-- CHECK-NEXT:   8648..8658 x22'length : global
-- CHECK-NEXT:   8648..8651 x22 : global
-- CHECK-NEXT:   8661..8663 66 : local
-- CHECK-NEXT:   8684..8707 x22'subtype'length + 67 : global
-- CHECK-NEXT:   8684..8702 x22'subtype'length : global
-- CHECK-NEXT:   8705..8707 67 : local
-- CHECK-NEXT:   8728..8751 x22'element'length + 68 : local
-- CHECK-NEXT:   8728..8746 x22'element'length : local
-- CHECK-NEXT:   8749..8751 68 : local
-- CHECK-NEXT:   8772..8787 x23'length + 69 : global
-- CHECK-NEXT:   8772..8782 x23'length : global
-- CHECK-NEXT:   8772..8775 x23 : global
-- CHECK-NEXT:   8785..8787 69 : local
-- CHECK-NEXT:   8808..8831 x23'subtype'length + 70 : global
-- CHECK-NEXT:   8808..8826 x23'subtype'length : global
-- CHECK-NEXT:   8829..8831 70 : local
-- CHECK-NEXT:   8852..8875 x23'element'length + 71 : local
-- CHECK-NEXT:   8852..8870 x23'element'length : local
-- CHECK-NEXT:   8873..8875 71 : local
-- CHECK-NEXT:   8896..8911 x24'length + 72 : global
-- CHECK-NEXT:   8896..8906 x24'length : global
-- CHECK-NEXT:   8896..8899 x24 : none
-- CHECK-NEXT:   8909..8911 72 : local
-- CHECK-NEXT:   8932..8955 x24'subtype'length + 73 : unknown
-- CHECK-NEXT:   8932..8950 x24'subtype'length : unknown
-- CHECK-NEXT:   8953..8955 73 : local
-- CHECK-NEXT:   8976..8999 x24'element'length + 74 : unknown
-- CHECK-NEXT:   8976..8994 x24'element'length : unknown
-- CHECK-NEXT:   8997..8999 74 : local
-- CHECK-NEXT:   9020..9035 x25'length + 75 : global
-- CHECK-NEXT:   9020..9030 x25'length : global
-- CHECK-NEXT:   9020..9023 x25 : none
-- CHECK-NEXT:   9033..9035 75 : local
-- CHECK-NEXT:   9056..9079 x25'subtype'length + 76 : unknown
-- CHECK-NEXT:   9056..9074 x25'subtype'length : unknown
-- CHECK-NEXT:   9077..9079 76 : local
-- CHECK-NEXT:   9100..9123 x25'element'length + 77 : unknown
-- CHECK-NEXT:   9100..9118 x25'element'length : unknown
-- CHECK-NEXT:   9121..9123 77 : local
-- CHECK-NEXT:   9144..9159 x26'length + 78 : global
-- CHECK-NEXT:   9144..9154 x26'length : global
-- CHECK-NEXT:   9144..9147 x26 : none
-- CHECK-NEXT:   9157..9159 78 : local
-- CHECK-NEXT:   9180..9203 x26'subtype'length + 79 : unknown
-- CHECK-NEXT:   9180..9198 x26'subtype'length : unknown
-- CHECK-NEXT:   9201..9203 79 : local
-- CHECK-NEXT:   9224..9247 x26'element'length + 80 : unknown
-- CHECK-NEXT:   9224..9242 x26'element'length : unknown
-- CHECK-NEXT:   9245..9247 80 : local
-- CHECK-NEXT:   9268..9283 x27'length + 81 : global
-- CHECK-NEXT:   9268..9278 x27'length : global
-- CHECK-NEXT:   9268..9271 x27 : none
-- CHECK-NEXT:   9281..9283 81 : local
-- CHECK-NEXT:   9304..9327 x27'subtype'length + 82 : unknown
-- CHECK-NEXT:   9304..9322 x27'subtype'length : unknown
-- CHECK-NEXT:   9325..9327 82 : local
-- CHECK-NEXT:   9348..9371 x27'element'length + 83 : unknown
-- CHECK-NEXT:   9348..9366 x27'element'length : unknown
-- CHECK-NEXT:   9369..9371 83 : local
-- CHECK-NEXT:   9392..9407 x28'length + 84 : global
-- CHECK-NEXT:   9392..9402 x28'length : global
-- CHECK-NEXT:   9392..9395 x28 : none
-- CHECK-NEXT:   9405..9407 84 : local
-- CHECK-NEXT:   9428..9451 x28'subtype'length + 85 : unknown
-- CHECK-NEXT:   9428..9446 x28'subtype'length : unknown
-- CHECK-NEXT:   9449..9451 85 : local
-- CHECK-NEXT:   9472..9495 x28'element'length + 86 : unknown
-- CHECK-NEXT:   9472..9490 x28'element'length : unknown
-- CHECK-NEXT:   9493..9495 86 : local
-- CHECK-NEXT:   9516..9531 x29'length + 87 : global
-- CHECK-NEXT:   9516..9526 x29'length : global
-- CHECK-NEXT:   9516..9519 x29 : none
-- CHECK-NEXT:   9529..9531 87 : local
-- CHECK-NEXT:   9552..9575 x29'subtype'length + 88 : unknown
-- CHECK-NEXT:   9552..9570 x29'subtype'length : unknown
-- CHECK-NEXT:   9573..9575 88 : local
-- CHECK-NEXT:   9596..9619 x29'element'length + 89 : unknown
-- CHECK-NEXT:   9596..9614 x29'element'length : unknown
-- CHECK-NEXT:   9617..9619 89 : local
-- CHECK-NEXT:   9640..9655 x30'length + 90 : local
-- CHECK-NEXT:   9640..9650 x30'length : local
-- CHECK-NEXT:   9640..9643 x30 : none
-- CHECK-NEXT:   9653..9655 90 : local
-- CHECK-NEXT:   9676..9699 x30'subtype'length + 91 : local
-- CHECK-NEXT:   9676..9694 x30'subtype'length : local
-- CHECK-NEXT:   9697..9699 91 : local
-- CHECK-NEXT:   9720..9743 x30'element'length + 92 : local
-- CHECK-NEXT:   9720..9738 x30'element'length : local
-- CHECK-NEXT:   9741..9743 92 : local
-- CHECK-NEXT:   9764..9779 x31'length + 93 : local
-- CHECK-NEXT:   9764..9774 x31'length : local
-- CHECK-NEXT:   9764..9767 x31 : none
-- CHECK-NEXT:   9777..9779 93 : local
-- CHECK-NEXT:   9800..9823 x31'subtype'length + 94 : local
-- CHECK-NEXT:   9800..9818 x31'subtype'length : local
-- CHECK-NEXT:   9821..9823 94 : local
-- CHECK-NEXT:   9844..9867 x31'element'length + 95 : local
-- CHECK-NEXT:   9844..9862 x31'element'length : local
-- CHECK-NEXT:   9865..9867 95 : local
-- CHECK-NEXT:   9888..9903 x32'length + 96 : local
-- CHECK-NEXT:   9888..9898 x32'length : local
-- CHECK-NEXT:   9888..9891 x32 : none
-- CHECK-NEXT:   9901..9903 96 : local
-- CHECK-NEXT:   9924..9947 x32'subtype'length + 97 : local
-- CHECK-NEXT:   9924..9942 x32'subtype'length : local
-- CHECK-NEXT:   9945..9947 97 : local
-- CHECK-NEXT:   9968..9991 x32'element'length + 98 : local
-- CHECK-NEXT:   9968..9986 x32'element'length : local
-- CHECK-NEXT:   9989..9991 98 : local
-- CHECK-NEXT:   10012..10027 x33'length + 99 : local
-- CHECK-NEXT:   10012..10022 x33'length : local
-- CHECK-NEXT:   10012..10015 x33 : none
-- CHECK-NEXT:   10025..10027 99 : local
-- CHECK-NEXT:   10048..10072 x33'subtype'length + 100 : local
-- CHECK-NEXT:   10048..10066 x33'subtype'length : local
-- CHECK-NEXT:   10069..10072 100 : local
-- CHECK-NEXT:   10093..10117 x33'element'length + 101 : local
-- CHECK-NEXT:   10093..10111 x33'element'length : local
-- CHECK-NEXT:   10114..10117 101 : local
-- CHECK-NEXT:   10138..10154 x34'length + 102 : global
-- CHECK-NEXT:   10138..10148 x34'length : global
-- CHECK-NEXT:   10138..10141 x34 : none
-- CHECK-NEXT:   10151..10154 102 : local
-- CHECK-NEXT:   10175..10199 x34'subtype'length + 103 : global
-- CHECK-NEXT:   10175..10193 x34'subtype'length : global
-- CHECK-NEXT:   10196..10199 103 : local
-- CHECK-NEXT:   10220..10244 x34'element'length + 104 : local
-- CHECK-NEXT:   10220..10238 x34'element'length : local
-- CHECK-NEXT:   10241..10244 104 : local
-- CHECK-NEXT:   10265..10281 x35'length + 105 : global
-- CHECK-NEXT:   10265..10275 x35'length : global
-- CHECK-NEXT:   10265..10268 x35 : none
-- CHECK-NEXT:   10278..10281 105 : local
-- CHECK-NEXT:   10302..10326 x35'subtype'length + 106 : global
-- CHECK-NEXT:   10302..10320 x35'subtype'length : global
-- CHECK-NEXT:   10323..10326 106 : local
-- CHECK-NEXT:   10347..10371 x35'element'length + 107 : local
-- CHECK-NEXT:   10347..10365 x35'element'length : local
-- CHECK-NEXT:   10368..10371 107 : local
-- CHECK-NEXT:   10392..10408 x36'length + 108 : global
-- CHECK-NEXT:   10392..10402 x36'length : global
-- CHECK-NEXT:   10392..10395 x36 : none
-- CHECK-NEXT:   10405..10408 108 : local
-- CHECK-NEXT:   10429..10453 x36'subtype'length + 109 : unknown
-- CHECK-NEXT:   10429..10447 x36'subtype'length : unknown
-- CHECK-NEXT:   10450..10453 109 : local
-- CHECK-NEXT:   10474..10498 x36'element'length + 110 : unknown
-- CHECK-NEXT:   10474..10492 x36'element'length : unknown
-- CHECK-NEXT:   10495..10498 110 : local
-- CHECK-NEXT:   10519..10535 x37'length + 111 : global
-- CHECK-NEXT:   10519..10529 x37'length : global
-- CHECK-NEXT:   10519..10522 x37 : none
-- CHECK-NEXT:   10532..10535 111 : local
-- CHECK-NEXT:   10556..10580 x37'subtype'length + 112 : unknown
-- CHECK-NEXT:   10556..10574 x37'subtype'length : unknown
-- CHECK-NEXT:   10577..10580 112 : local
-- CHECK-NEXT:   10601..10625 x37'element'length + 113 : unknown
-- CHECK-NEXT:   10601..10619 x37'element'length : unknown
-- CHECK-NEXT:   10622..10625 113 : local
-- CHECK-NEXT:   10646..10662 x38'length + 114 : global
-- CHECK-NEXT:   10646..10656 x38'length : global
-- CHECK-NEXT:   10646..10649 x38 : none
-- CHECK-NEXT:   10659..10662 114 : local
-- CHECK-NEXT:   10683..10707 x38'subtype'length + 115 : unknown
-- CHECK-NEXT:   10683..10701 x38'subtype'length : unknown
-- CHECK-NEXT:   10704..10707 115 : local
-- CHECK-NEXT:   10728..10752 x38'element'length + 116 : unknown
-- CHECK-NEXT:   10728..10746 x38'element'length : unknown
-- CHECK-NEXT:   10749..10752 116 : local
-- CHECK-NEXT:   10773..10789 x39'length + 117 : global
-- CHECK-NEXT:   10773..10783 x39'length : global
-- CHECK-NEXT:   10773..10776 x39 : none
-- CHECK-NEXT:   10786..10789 117 : local
-- CHECK-NEXT:   10810..10834 x39'subtype'length + 118 : unknown
-- CHECK-NEXT:   10810..10828 x39'subtype'length : unknown
-- CHECK-NEXT:   10831..10834 118 : local
-- CHECK-NEXT:   10855..10879 x39'element'length + 119 : unknown
-- CHECK-NEXT:   10855..10873 x39'element'length : unknown
-- CHECK-NEXT:   10876..10879 119 : local
-- CHECK-NEXT:   10900..10916 x40'length + 120 : global
-- CHECK-NEXT:   10900..10910 x40'length : global
-- CHECK-NEXT:   10900..10903 x40 : none
-- CHECK-NEXT:   10913..10916 120 : local
-- CHECK-NEXT:   10937..10961 x40'subtype'length + 121 : unknown
-- CHECK-NEXT:   10937..10955 x40'subtype'length : unknown
-- CHECK-NEXT:   10958..10961 121 : local
-- CHECK-NEXT:   10982..11006 x40'element'length + 122 : unknown
-- CHECK-NEXT:   10982..11000 x40'element'length : unknown
-- CHECK-NEXT:   11003..11006 122 : local
-- CHECK-NEXT:   11027..11043 x41'length + 123 : global
-- CHECK-NEXT:   11027..11037 x41'length : global
-- CHECK-NEXT:   11027..11030 x41 : none
-- CHECK-NEXT:   11040..11043 123 : local
-- CHECK-NEXT:   11064..11088 x41'subtype'length + 124 : unknown
-- CHECK-NEXT:   11064..11082 x41'subtype'length : unknown
-- CHECK-NEXT:   11085..11088 124 : local
-- CHECK-NEXT:   11109..11133 x41'element'length + 125 : unknown
-- CHECK-NEXT:   11109..11127 x41'element'length : unknown
-- CHECK-NEXT:   11130..11133 125 : local
-- CHECK-NEXT:   11154..11170 x42'length + 126 : local
-- CHECK-NEXT:   11154..11164 x42'length : local
-- CHECK-NEXT:   11154..11157 x42 : none
-- CHECK-NEXT:   11167..11170 126 : local
-- CHECK-NEXT:   11191..11215 x42'subtype'length + 127 : local
-- CHECK-NEXT:   11191..11209 x42'subtype'length : local
-- CHECK-NEXT:   11212..11215 127 : local
-- CHECK-NEXT:   11236..11260 x42'element'length + 128 : local
-- CHECK-NEXT:   11236..11254 x42'element'length : local
-- CHECK-NEXT:   11257..11260 128 : local
-- CHECK-NEXT:   11281..11297 x43'length + 129 : local
-- CHECK-NEXT:   11281..11291 x43'length : local
-- CHECK-NEXT:   11281..11284 x43 : none
-- CHECK-NEXT:   11294..11297 129 : local
-- CHECK-NEXT:   11318..11342 x43'subtype'length + 130 : local
-- CHECK-NEXT:   11318..11336 x43'subtype'length : local
-- CHECK-NEXT:   11339..11342 130 : local
-- CHECK-NEXT:   11363..11387 x43'element'length + 131 : local
-- CHECK-NEXT:   11363..11381 x43'element'length : local
-- CHECK-NEXT:   11384..11387 131 : local
-- CHECK-NEXT:   11408..11424 x44'length + 132 : local
-- CHECK-NEXT:   11408..11418 x44'length : local
-- CHECK-NEXT:   11408..11411 x44 : none
-- CHECK-NEXT:   11421..11424 132 : local
-- CHECK-NEXT:   11445..11469 x44'subtype'length + 133 : local
-- CHECK-NEXT:   11445..11463 x44'subtype'length : local
-- CHECK-NEXT:   11466..11469 133 : local
-- CHECK-NEXT:   11490..11514 x44'element'length + 134 : local
-- CHECK-NEXT:   11490..11508 x44'element'length : local
-- CHECK-NEXT:   11511..11514 134 : local
-- CHECK-NEXT:   11535..11551 x45'length + 135 : local
-- CHECK-NEXT:   11535..11545 x45'length : local
-- CHECK-NEXT:   11535..11538 x45 : none
-- CHECK-NEXT:   11548..11551 135 : local
-- CHECK-NEXT:   11572..11596 x45'subtype'length + 136 : local
-- CHECK-NEXT:   11572..11590 x45'subtype'length : local
-- CHECK-NEXT:   11593..11596 136 : local
-- CHECK-NEXT:   11617..11641 x45'element'length + 137 : local
-- CHECK-NEXT:   11617..11635 x45'element'length : local
-- CHECK-NEXT:   11638..11641 137 : local
-- CHECK-NEXT:   11662..11678 x46'length + 138 : global
-- CHECK-NEXT:   11662..11672 x46'length : global
-- CHECK-NEXT:   11662..11665 x46 : none
-- CHECK-NEXT:   11675..11678 138 : local
-- CHECK-NEXT:   11699..11723 x46'subtype'length + 139 : global
-- CHECK-NEXT:   11699..11717 x46'subtype'length : global
-- CHECK-NEXT:   11720..11723 139 : local
-- CHECK-NEXT:   11744..11768 x46'element'length + 140 : local
-- CHECK-NEXT:   11744..11762 x46'element'length : local
-- CHECK-NEXT:   11765..11768 140 : local
-- CHECK-NEXT:   11789..11805 x47'length + 141 : global
-- CHECK-NEXT:   11789..11799 x47'length : global
-- CHECK-NEXT:   11789..11792 x47 : none
-- CHECK-NEXT:   11802..11805 141 : local
-- CHECK-NEXT:   11826..11850 x47'subtype'length + 142 : global
-- CHECK-NEXT:   11826..11844 x47'subtype'length : global
-- CHECK-NEXT:   11847..11850 142 : local
-- CHECK-NEXT:   11871..11895 x47'element'length + 143 : local
-- CHECK-NEXT:   11871..11889 x47'element'length : local
-- CHECK-NEXT:   11892..11895 143 : local
-- CHECK-NEXT:   11916..11932 x48'length + 144 : global
-- CHECK-NEXT:   11916..11926 x48'length : global
-- CHECK-NEXT:   11916..11919 x48 : none
-- CHECK-NEXT:   11929..11932 144 : local
-- CHECK-NEXT:   11953..11977 x48'subtype'length + 145 : unknown
-- CHECK-NEXT:   11953..11971 x48'subtype'length : unknown
-- CHECK-NEXT:   11974..11977 145 : local
-- CHECK-NEXT:   11998..12022 x48'element'length + 146 : unknown
-- CHECK-NEXT:   11998..12016 x48'element'length : unknown
-- CHECK-NEXT:   12019..12022 146 : local
-- CHECK-NEXT:   12043..12059 x49'length + 147 : global
-- CHECK-NEXT:   12043..12053 x49'length : global
-- CHECK-NEXT:   12043..12046 x49 : none
-- CHECK-NEXT:   12056..12059 147 : local
-- CHECK-NEXT:   12080..12104 x49'subtype'length + 148 : unknown
-- CHECK-NEXT:   12080..12098 x49'subtype'length : unknown
-- CHECK-NEXT:   12101..12104 148 : local
-- CHECK-NEXT:   12125..12149 x49'element'length + 149 : unknown
-- CHECK-NEXT:   12125..12143 x49'element'length : unknown
-- CHECK-NEXT:   12146..12149 149 : local
-- CHECK-NEXT:   12170..12186 x50'length + 150 : global
-- CHECK-NEXT:   12170..12180 x50'length : global
-- CHECK-NEXT:   12170..12173 x50 : none
-- CHECK-NEXT:   12183..12186 150 : local
-- CHECK-NEXT:   12207..12231 x50'subtype'length + 151 : unknown
-- CHECK-NEXT:   12207..12225 x50'subtype'length : unknown
-- CHECK-NEXT:   12228..12231 151 : local
-- CHECK-NEXT:   12252..12276 x50'element'length + 152 : unknown
-- CHECK-NEXT:   12252..12270 x50'element'length : unknown
-- CHECK-NEXT:   12273..12276 152 : local
-- CHECK-NEXT:   12297..12313 x51'length + 153 : global
-- CHECK-NEXT:   12297..12307 x51'length : global
-- CHECK-NEXT:   12297..12300 x51 : none
-- CHECK-NEXT:   12310..12313 153 : local
-- CHECK-NEXT:   12334..12358 x51'subtype'length + 154 : unknown
-- CHECK-NEXT:   12334..12352 x51'subtype'length : unknown
-- CHECK-NEXT:   12355..12358 154 : local
-- CHECK-NEXT:   12379..12403 x51'element'length + 155 : unknown
-- CHECK-NEXT:   12379..12397 x51'element'length : unknown
-- CHECK-NEXT:   12400..12403 155 : local
-- CHECK-NEXT:   12424..12440 x52'length + 156 : global
-- CHECK-NEXT:   12424..12434 x52'length : global
-- CHECK-NEXT:   12424..12427 x52 : none
-- CHECK-NEXT:   12437..12440 156 : local
-- CHECK-NEXT:   12461..12485 x52'subtype'length + 157 : unknown
-- CHECK-NEXT:   12461..12479 x52'subtype'length : unknown
-- CHECK-NEXT:   12482..12485 157 : local
-- CHECK-NEXT:   12506..12530 x52'element'length + 158 : unknown
-- CHECK-NEXT:   12506..12524 x52'element'length : unknown
-- CHECK-NEXT:   12527..12530 158 : local
-- CHECK-NEXT:   12551..12567 x53'length + 159 : global
-- CHECK-NEXT:   12551..12561 x53'length : global
-- CHECK-NEXT:   12551..12554 x53 : none
-- CHECK-NEXT:   12564..12567 159 : local
-- CHECK-NEXT:   12588..12612 x53'subtype'length + 160 : unknown
-- CHECK-NEXT:   12588..12606 x53'subtype'length : unknown
-- CHECK-NEXT:   12609..12612 160 : local
-- CHECK-NEXT:   12633..12657 x53'element'length + 161 : unknown
-- CHECK-NEXT:   12633..12651 x53'element'length : unknown
-- CHECK-NEXT:   12654..12657 161 : local
-- CHECK-NEXT:   12805..12821 x55'length + 165 : global
-- CHECK-NEXT:   12805..12815 x55'length : global
-- CHECK-NEXT:   12805..12808 x55 : none
-- CHECK-NEXT:   12818..12821 165 : local
-- CHECK-NEXT:   12842..12866 x55'subtype'length + 166 : unknown
-- CHECK-NEXT:   12842..12860 x55'subtype'length : unknown
-- CHECK-NEXT:   12863..12866 166 : local
-- CHECK-NEXT:   12887..12911 x55'element'length + 167 : unknown
-- CHECK-NEXT:   12887..12905 x55'element'length : unknown
-- CHECK-NEXT:   12908..12911 167 : local
-- CHECK-NEXT:   13059..13075 x57'length + 171 : global
-- CHECK-NEXT:   13059..13069 x57'length : global
-- CHECK-NEXT:   13059..13062 x57 : none
-- CHECK-NEXT:   13072..13075 171 : local
-- CHECK-NEXT:   13096..13120 x57'subtype'length + 172 : unknown
-- CHECK-NEXT:   13096..13114 x57'subtype'length : unknown
-- CHECK-NEXT:   13117..13120 172 : local
-- CHECK-NEXT:   13141..13165 x57'element'length + 173 : unknown
-- CHECK-NEXT:   13141..13159 x57'element'length : unknown
-- CHECK-NEXT:   13162..13165 173 : local
-- CHECK-NEXT:   13313..13329 x59'length + 177 : global
-- CHECK-NEXT:   13313..13323 x59'length : global
-- CHECK-NEXT:   13313..13316 x59 : none
-- CHECK-NEXT:   13326..13329 177 : local
-- CHECK-NEXT:   13350..13374 x59'subtype'length + 178 : unknown
-- CHECK-NEXT:   13350..13368 x59'subtype'length : unknown
-- CHECK-NEXT:   13371..13374 178 : local
-- CHECK-NEXT:   13395..13419 x59'element'length + 179 : unknown
-- CHECK-NEXT:   13395..13413 x59'element'length : unknown
-- CHECK-NEXT:   13416..13419 179 : local
-- CHECK-NEXT:   13567..13583 x61'length + 183 : local
-- CHECK-NEXT:   13567..13577 x61'length : local
-- CHECK-NEXT:   13567..13570 x61 : none
-- CHECK-NEXT:   13580..13583 183 : local
-- CHECK-NEXT:   13604..13628 x61'subtype'length + 184 : local
-- CHECK-NEXT:   13604..13622 x61'subtype'length : local
-- CHECK-NEXT:   13625..13628 184 : local
-- CHECK-NEXT:   13649..13673 x61'element'length + 185 : local
-- CHECK-NEXT:   13649..13667 x61'element'length : local
-- CHECK-NEXT:   13670..13673 185 : local
-- CHECK-NEXT:   13821..13837 x63'length + 189 : local
-- CHECK-NEXT:   13821..13831 x63'length : local
-- CHECK-NEXT:   13821..13824 x63 : none
-- CHECK-NEXT:   13834..13837 189 : local
-- CHECK-NEXT:   13858..13882 x63'subtype'length + 190 : local
-- CHECK-NEXT:   13858..13876 x63'subtype'length : local
-- CHECK-NEXT:   13879..13882 190 : local
-- CHECK-NEXT:   13903..13927 x63'element'length + 191 : local
-- CHECK-NEXT:   13903..13921 x63'element'length : local
-- CHECK-NEXT:   13924..13927 191 : local
-- CHECK-NEXT:   14075..14091 x65'length + 195 : global
-- CHECK-NEXT:   14075..14085 x65'length : global
-- CHECK-NEXT:   14075..14078 x65 : none
-- CHECK-NEXT:   14088..14091 195 : local
-- CHECK-NEXT:   14112..14136 x65'subtype'length + 196 : global
-- CHECK-NEXT:   14112..14130 x65'subtype'length : global
-- CHECK-NEXT:   14133..14136 196 : local
-- CHECK-NEXT:   14157..14181 x65'element'length + 197 : local
-- CHECK-NEXT:   14157..14175 x65'element'length : local
-- CHECK-NEXT:   14178..14181 197 : local
-- CHECK-NEXT:   14329..14345 x67'length + 201 : global
-- CHECK-NEXT:   14329..14339 x67'length : global
-- CHECK-NEXT:   14329..14332 x67 : none
-- CHECK-NEXT:   14342..14345 201 : local
-- CHECK-NEXT:   14366..14390 x67'subtype'length + 202 : global
-- CHECK-NEXT:   14366..14384 x67'subtype'length : global
-- CHECK-NEXT:   14387..14390 202 : local
-- CHECK-NEXT:   14411..14435 x67'element'length + 203 : local
-- CHECK-NEXT:   14411..14429 x67'element'length : local
-- CHECK-NEXT:   14432..14435 203 : local
-- CHECK-NEXT:   14583..14599 x69'length + 207 : local
-- CHECK-NEXT:   14583..14593 x69'length : local
-- CHECK-NEXT:   14583..14586 x69 : none
-- CHECK-NEXT:   14596..14599 207 : local
-- CHECK-NEXT:   14620..14644 x69'subtype'length + 208 : local
-- CHECK-NEXT:   14620..14638 x69'subtype'length : local
-- CHECK-NEXT:   14641..14644 208 : local
-- CHECK-NEXT:   14665..14689 x69'element'length + 209 : local
-- CHECK-NEXT:   14665..14683 x69'element'length : local
-- CHECK-NEXT:   14686..14689 209 : local
-- CHECK-NEXT:   14837..14853 x71'length + 213 : global
-- CHECK-NEXT:   14837..14847 x71'length : global
-- CHECK-NEXT:   14837..14840 x71 : none
-- CHECK-NEXT:   14850..14853 213 : local
-- CHECK-NEXT:   14874..14898 x71'subtype'length + 214 : global
-- CHECK-NEXT:   14874..14892 x71'subtype'length : global
-- CHECK-NEXT:   14895..14898 214 : local
-- CHECK-NEXT:   14919..14943 x71'element'length + 215 : local
-- CHECK-NEXT:   14919..14937 x71'element'length : local
-- CHECK-NEXT:   14940..14943 215 : local
-- CHECK-NEXT:   14964..14980 x72'length + 216 : local
-- CHECK-NEXT:   14964..14974 x72'length : local
-- CHECK-NEXT:   14964..14967 x72 : global
-- CHECK-NEXT:   14977..14980 216 : local
-- CHECK-NEXT:   15001..15025 x72'subtype'length + 217 : local
-- CHECK-NEXT:   15001..15019 x72'subtype'length : local
-- CHECK-NEXT:   15022..15025 217 : local
-- CHECK-NEXT:   15046..15062 x73'length + 219 : local
-- CHECK-NEXT:   15046..15056 x73'length : local
-- CHECK-NEXT:   15046..15049 x73 : global
-- CHECK-NEXT:   15059..15062 219 : local
-- CHECK-NEXT:   15083..15107 x73'subtype'length + 220 : local
-- CHECK-NEXT:   15083..15101 x73'subtype'length : local
-- CHECK-NEXT:   15104..15107 220 : local
-- CHECK-NEXT:   15128..15144 x74'length + 222 : local
-- CHECK-NEXT:   15128..15138 x74'length : local
-- CHECK-NEXT:   15128..15131 x74 : global
-- CHECK-NEXT:   15141..15144 222 : local
-- CHECK-NEXT:   15165..15189 x74'subtype'length + 223 : local
-- CHECK-NEXT:   15165..15183 x74'subtype'length : local
-- CHECK-NEXT:   15186..15189 223 : local
-- CHECK-NEXT:   15210..15226 x75'length + 225 : local
-- CHECK-NEXT:   15210..15220 x75'length : local
-- CHECK-NEXT:   15210..15213 x75 : global
-- CHECK-NEXT:   15223..15226 225 : local
-- CHECK-NEXT:   15247..15271 x75'subtype'length + 226 : local
-- CHECK-NEXT:   15247..15265 x75'subtype'length : local
-- CHECK-NEXT:   15268..15271 226 : local
-- CHECK-NEXT:   15292..15308 x76'length + 228 : local
-- CHECK-NEXT:   15292..15302 x76'length : local
-- CHECK-NEXT:   15292..15295 x76 : local
-- CHECK-NEXT:   15305..15308 228 : local
-- CHECK-NEXT:   15329..15353 x76'subtype'length + 229 : local
-- CHECK-NEXT:   15329..15347 x76'subtype'length : local
-- CHECK-NEXT:   15350..15353 229 : local
-- CHECK-NEXT:   15374..15390 x77'length + 231 : local
-- CHECK-NEXT:   15374..15384 x77'length : local
-- CHECK-NEXT:   15374..15377 x77 : local
-- CHECK-NEXT:   15387..15390 231 : local
-- CHECK-NEXT:   15411..15435 x77'subtype'length + 232 : local
-- CHECK-NEXT:   15411..15429 x77'subtype'length : local
-- CHECK-NEXT:   15432..15435 232 : local
-- CHECK-NEXT:   15456..15472 x78'length + 234 : local
-- CHECK-NEXT:   15456..15466 x78'length : local
-- CHECK-NEXT:   15456..15459 x78 : local
-- CHECK-NEXT:   15469..15472 234 : local
-- CHECK-NEXT:   15493..15517 x78'subtype'length + 235 : local
-- CHECK-NEXT:   15493..15511 x78'subtype'length : local
-- CHECK-NEXT:   15514..15517 235 : local
-- CHECK-NEXT:   15538..15554 x79'length + 237 : local
-- CHECK-NEXT:   15538..15548 x79'length : local
-- CHECK-NEXT:   15538..15541 x79 : local
-- CHECK-NEXT:   15551..15554 237 : local
-- CHECK-NEXT:   15575..15599 x79'subtype'length + 238 : local
-- CHECK-NEXT:   15575..15593 x79'subtype'length : local
-- CHECK-NEXT:   15596..15599 238 : local
-- CHECK-NEXT:   15620..15636 x80'length + 240 : global
-- CHECK-NEXT:   15620..15630 x80'length : global
-- CHECK-NEXT:   15620..15623 x80 : global
-- CHECK-NEXT:   15633..15636 240 : local
-- CHECK-NEXT:   15657..15681 x80'subtype'length + 241 : global
-- CHECK-NEXT:   15657..15675 x80'subtype'length : global
-- CHECK-NEXT:   15678..15681 241 : local
-- CHECK-NEXT:   15702..15718 x81'length + 243 : global
-- CHECK-NEXT:   15702..15712 x81'length : global
-- CHECK-NEXT:   15702..15705 x81 : global
-- CHECK-NEXT:   15715..15718 243 : local
-- CHECK-NEXT:   15739..15763 x81'subtype'length + 244 : global
-- CHECK-NEXT:   15739..15757 x81'subtype'length : global
-- CHECK-NEXT:   15760..15763 244 : local
-- CHECK-NEXT:   15784..15800 x82'length + 246 : local
-- CHECK-NEXT:   15784..15794 x82'length : local
-- CHECK-NEXT:   15784..15787 x82 : global
-- CHECK-NEXT:   15797..15800 246 : local
-- CHECK-NEXT:   15821..15845 x82'subtype'length + 247 : local
-- CHECK-NEXT:   15821..15839 x82'subtype'length : local
-- CHECK-NEXT:   15842..15845 247 : local
-- CHECK-NEXT:   15866..15882 x83'length + 249 : local
-- CHECK-NEXT:   15866..15876 x83'length : local
-- CHECK-NEXT:   15866..15869 x83 : global
-- CHECK-NEXT:   15879..15882 249 : local
-- CHECK-NEXT:   15903..15927 x83'subtype'length + 250 : local
-- CHECK-NEXT:   15903..15921 x83'subtype'length : local
-- CHECK-NEXT:   15924..15927 250 : local
-- CHECK-NEXT:   15948..15964 x84'length + 252 : local
-- CHECK-NEXT:   15948..15958 x84'length : local
-- CHECK-NEXT:   15948..15951 x84 : local
-- CHECK-NEXT:   15961..15964 252 : local
-- CHECK-NEXT:   15985..16009 x84'subtype'length + 253 : local
-- CHECK-NEXT:   15985..16003 x84'subtype'length : local
-- CHECK-NEXT:   16006..16009 253 : local
-- CHECK-NEXT:   16030..16046 x85'length + 255 : local
-- CHECK-NEXT:   16030..16040 x85'length : local
-- CHECK-NEXT:   16030..16033 x85 : local
-- CHECK-NEXT:   16043..16046 255 : local
-- CHECK-NEXT:   16067..16091 x85'subtype'length + 256 : local
-- CHECK-NEXT:   16067..16085 x85'subtype'length : local
-- CHECK-NEXT:   16088..16091 256 : local
-- CHECK-NEXT:   16112..16128 x86'length + 258 : local
-- CHECK-NEXT:   16112..16122 x86'length : local
-- CHECK-NEXT:   16112..16115 x86 : local
-- CHECK-NEXT:   16125..16128 258 : local
-- CHECK-NEXT:   16149..16173 x86'subtype'length + 259 : local
-- CHECK-NEXT:   16149..16167 x86'subtype'length : local
-- CHECK-NEXT:   16170..16173 259 : local
-- CHECK-NEXT:   16194..16210 x87'length + 261 : local
-- CHECK-NEXT:   16194..16204 x87'length : local
-- CHECK-NEXT:   16194..16197 x87 : local
-- CHECK-NEXT:   16207..16210 261 : local
-- CHECK-NEXT:   16231..16255 x87'subtype'length + 262 : local
-- CHECK-NEXT:   16231..16249 x87'subtype'length : local
-- CHECK-NEXT:   16252..16255 262 : local
-- CHECK-NEXT:   16276..16292 x88'length + 264 : global
-- CHECK-NEXT:   16276..16286 x88'length : global
-- CHECK-NEXT:   16276..16279 x88 : none
-- CHECK-NEXT:   16289..16292 264 : local
-- CHECK-NEXT:   16313..16337 x88'subtype'length + 265 : unknown
-- CHECK-NEXT:   16313..16331 x88'subtype'length : unknown
-- CHECK-NEXT:   16334..16337 265 : local
-- CHECK-NEXT:   16358..16374 x89'length + 267 : global
-- CHECK-NEXT:   16358..16368 x89'length : global
-- CHECK-NEXT:   16358..16361 x89 : none
-- CHECK-NEXT:   16371..16374 267 : local
-- CHECK-NEXT:   16395..16419 x89'subtype'length + 268 : unknown
-- CHECK-NEXT:   16395..16413 x89'subtype'length : unknown
-- CHECK-NEXT:   16416..16419 268 : local
-- CHECK-NEXT:   16440..16456 x90'length + 270 : global
-- CHECK-NEXT:   16440..16450 x90'length : global
-- CHECK-NEXT:   16440..16443 x90 : none
-- CHECK-NEXT:   16453..16456 270 : local
-- CHECK-NEXT:   16477..16501 x90'subtype'length + 271 : unknown
-- CHECK-NEXT:   16477..16495 x90'subtype'length : unknown
-- CHECK-NEXT:   16498..16501 271 : local
-- CHECK-NEXT:   16522..16538 x91'length + 273 : global
-- CHECK-NEXT:   16522..16532 x91'length : global
-- CHECK-NEXT:   16522..16525 x91 : none
-- CHECK-NEXT:   16535..16538 273 : local
-- CHECK-NEXT:   16559..16583 x91'subtype'length + 274 : unknown
-- CHECK-NEXT:   16559..16577 x91'subtype'length : unknown
-- CHECK-NEXT:   16580..16583 274 : local
-- CHECK-NEXT:   16604..16620 x92'length + 276 : local
-- CHECK-NEXT:   16604..16614 x92'length : local
-- CHECK-NEXT:   16604..16607 x92 : none
-- CHECK-NEXT:   16617..16620 276 : local
-- CHECK-NEXT:   16641..16665 x92'subtype'length + 277 : local
-- CHECK-NEXT:   16641..16659 x92'subtype'length : local
-- CHECK-NEXT:   16662..16665 277 : local
-- CHECK-NEXT:   16686..16702 x93'length + 279 : local
-- CHECK-NEXT:   16686..16696 x93'length : local
-- CHECK-NEXT:   16686..16689 x93 : none
-- CHECK-NEXT:   16699..16702 279 : local
-- CHECK-NEXT:   16723..16747 x93'subtype'length + 280 : local
-- CHECK-NEXT:   16723..16741 x93'subtype'length : local
-- CHECK-NEXT:   16744..16747 280 : local
-- CHECK-NEXT:   16768..16784 x94'length + 282 : local
-- CHECK-NEXT:   16768..16778 x94'length : local
-- CHECK-NEXT:   16768..16771 x94 : none
-- CHECK-NEXT:   16781..16784 282 : local
-- CHECK-NEXT:   16805..16829 x94'subtype'length + 283 : local
-- CHECK-NEXT:   16805..16823 x94'subtype'length : local
-- CHECK-NEXT:   16826..16829 283 : local
-- CHECK-NEXT:   16850..16866 x95'length + 285 : local
-- CHECK-NEXT:   16850..16860 x95'length : local
-- CHECK-NEXT:   16850..16853 x95 : none
-- CHECK-NEXT:   16863..16866 285 : local
-- CHECK-NEXT:   16887..16911 x95'subtype'length + 286 : local
-- CHECK-NEXT:   16887..16905 x95'subtype'length : local
-- CHECK-NEXT:   16908..16911 286 : local
-- CHECK-NEXT:   16932..16948 x96'length + 288 : global
-- CHECK-NEXT:   16932..16942 x96'length : global
-- CHECK-NEXT:   16932..16935 x96 : none
-- CHECK-NEXT:   16945..16948 288 : local
-- CHECK-NEXT:   16969..16993 x96'subtype'length + 289 : unknown
-- CHECK-NEXT:   16969..16987 x96'subtype'length : unknown
-- CHECK-NEXT:   16990..16993 289 : local
-- CHECK-NEXT:   17014..17030 x97'length + 291 : global
-- CHECK-NEXT:   17014..17024 x97'length : global
-- CHECK-NEXT:   17014..17017 x97 : none
-- CHECK-NEXT:   17027..17030 291 : local
-- CHECK-NEXT:   17051..17075 x97'subtype'length + 292 : unknown
-- CHECK-NEXT:   17051..17069 x97'subtype'length : unknown
-- CHECK-NEXT:   17072..17075 292 : local
-- CHECK-NEXT:   17096..17112 x98'length + 294 : global
-- CHECK-NEXT:   17096..17106 x98'length : global
-- CHECK-NEXT:   17096..17099 x98 : none
-- CHECK-NEXT:   17109..17112 294 : local
-- CHECK-NEXT:   17133..17157 x98'subtype'length + 295 : unknown
-- CHECK-NEXT:   17133..17151 x98'subtype'length : unknown
-- CHECK-NEXT:   17154..17157 295 : local
-- CHECK-NEXT:   17178..17194 x99'length + 297 : global
-- CHECK-NEXT:   17178..17188 x99'length : global
-- CHECK-NEXT:   17178..17181 x99 : none
-- CHECK-NEXT:   17191..17194 297 : local
-- CHECK-NEXT:   17215..17239 x99'subtype'length + 298 : unknown
-- CHECK-NEXT:   17215..17233 x99'subtype'length : unknown
-- CHECK-NEXT:   17236..17239 298 : local
-- CHECK-NEXT:   17260..17277 x100'length + 300 : local
-- CHECK-NEXT:   17260..17271 x100'length : local
-- CHECK-NEXT:   17260..17264 x100 : none
-- CHECK-NEXT:   17274..17277 300 : local
-- CHECK-NEXT:   17298..17323 x100'subtype'length + 301 : local
-- CHECK-NEXT:   17298..17317 x100'subtype'length : local
-- CHECK-NEXT:   17320..17323 301 : local
-- CHECK-NEXT:   17344..17361 x101'length + 303 : local
-- CHECK-NEXT:   17344..17355 x101'length : local
-- CHECK-NEXT:   17344..17348 x101 : none
-- CHECK-NEXT:   17358..17361 303 : local
-- CHECK-NEXT:   17382..17407 x101'subtype'length + 304 : local
-- CHECK-NEXT:   17382..17401 x101'subtype'length : local
-- CHECK-NEXT:   17404..17407 304 : local
-- CHECK-NEXT:   17428..17445 x102'length + 306 : local
-- CHECK-NEXT:   17428..17439 x102'length : local
-- CHECK-NEXT:   17428..17432 x102 : none
-- CHECK-NEXT:   17442..17445 306 : local
-- CHECK-NEXT:   17466..17491 x102'subtype'length + 307 : local
-- CHECK-NEXT:   17466..17485 x102'subtype'length : local
-- CHECK-NEXT:   17488..17491 307 : local
-- CHECK-NEXT:   17512..17529 x103'length + 309 : local
-- CHECK-NEXT:   17512..17523 x103'length : local
-- CHECK-NEXT:   17512..17516 x103 : none
-- CHECK-NEXT:   17526..17529 309 : local
-- CHECK-NEXT:   17550..17575 x103'subtype'length + 310 : local
-- CHECK-NEXT:   17550..17569 x103'subtype'length : local
-- CHECK-NEXT:   17572..17575 310 : local
-- CHECK-NEXT:   17596..17613 x104'length + 312 : global
-- CHECK-NEXT:   17596..17607 x104'length : global
-- CHECK-NEXT:   17596..17600 x104 : none
-- CHECK-NEXT:   17610..17613 312 : local
-- CHECK-NEXT:   17634..17659 x104'subtype'length + 313 : unknown
-- CHECK-NEXT:   17634..17653 x104'subtype'length : unknown
-- CHECK-NEXT:   17656..17659 313 : local
-- CHECK-NEXT:   17680..17697 x105'length + 315 : global
-- CHECK-NEXT:   17680..17691 x105'length : global
-- CHECK-NEXT:   17680..17684 x105 : none
-- CHECK-NEXT:   17694..17697 315 : local
-- CHECK-NEXT:   17718..17743 x105'subtype'length + 316 : unknown
-- CHECK-NEXT:   17718..17737 x105'subtype'length : unknown
-- CHECK-NEXT:   17740..17743 316 : local
-- CHECK-NEXT:   17764..17781 x106'length + 318 : local
-- CHECK-NEXT:   17764..17775 x106'length : local
-- CHECK-NEXT:   17764..17768 x106 : none
-- CHECK-NEXT:   17778..17781 318 : local
-- CHECK-NEXT:   17802..17827 x106'subtype'length + 319 : local
-- CHECK-NEXT:   17802..17821 x106'subtype'length : local
-- CHECK-NEXT:   17824..17827 319 : local
-- CHECK-NEXT:   17848..17865 x107'length + 321 : local
-- CHECK-NEXT:   17848..17859 x107'length : local
-- CHECK-NEXT:   17848..17852 x107 : none
-- CHECK-NEXT:   17862..17865 321 : local
-- CHECK-NEXT:   17886..17911 x107'subtype'length + 322 : local
-- CHECK-NEXT:   17886..17905 x107'subtype'length : local
-- CHECK-NEXT:   17908..17911 322 : local
-- CHECK-NEXT:   18016..18033 x109'length + 327 : global
-- CHECK-NEXT:   18016..18027 x109'length : global
-- CHECK-NEXT:   18016..18020 x109 : none
-- CHECK-NEXT:   18030..18033 327 : local
-- CHECK-NEXT:   18054..18079 x109'subtype'length + 328 : unknown
-- CHECK-NEXT:   18054..18073 x109'subtype'length : unknown
-- CHECK-NEXT:   18076..18079 328 : local
-- CHECK-NEXT:   18184..18201 x111'length + 333 : global
-- CHECK-NEXT:   18184..18195 x111'length : global
-- CHECK-NEXT:   18184..18188 x111 : none
-- CHECK-NEXT:   18198..18201 333 : local
-- CHECK-NEXT:   18222..18247 x111'subtype'length + 334 : unknown
-- CHECK-NEXT:   18222..18241 x111'subtype'length : unknown
-- CHECK-NEXT:   18244..18247 334 : local
-- CHECK-NEXT:   18352..18369 x113'length + 339 : local
-- CHECK-NEXT:   18352..18363 x113'length : local
-- CHECK-NEXT:   18352..18356 x113 : none
-- CHECK-NEXT:   18366..18369 339 : local
-- CHECK-NEXT:   18390..18415 x113'subtype'length + 340 : local
-- CHECK-NEXT:   18390..18409 x113'subtype'length : local
-- CHECK-NEXT:   18412..18415 340 : local
-- CHECK-NEXT:   18520..18537 x115'length + 345 : local
-- CHECK-NEXT:   18520..18531 x115'length : local
-- CHECK-NEXT:   18520..18524 x115 : none
-- CHECK-NEXT:   18534..18537 345 : local
-- CHECK-NEXT:   18558..18583 x115'subtype'length + 346 : local
-- CHECK-NEXT:   18558..18577 x115'subtype'length : local
-- CHECK-NEXT:   18580..18583 346 : local
-- CHECK-NEXT:   18688..18705 x117'length + 351 : local
-- CHECK-NEXT:   18688..18699 x117'length : local
-- CHECK-NEXT:   18688..18692 x117 : none
-- CHECK-NEXT:   18702..18705 351 : local
-- CHECK-NEXT:   18726..18751 x117'subtype'length + 352 : local
-- CHECK-NEXT:   18726..18745 x117'subtype'length : local
-- CHECK-NEXT:   18748..18751 352 : local
-- CHECK-NEXT:   18856..18873 x119'length + 357 : local
-- CHECK-NEXT:   18856..18867 x119'length : local
-- CHECK-NEXT:   18856..18860 x119 : none
-- CHECK-NEXT:   18870..18873 357 : local
-- CHECK-NEXT:   18894..18919 x119'subtype'length + 358 : local
-- CHECK-NEXT:   18894..18913 x119'subtype'length : local
-- CHECK-NEXT:   18916..18919 358 : local
-- CHECK-NEXT:   18940..18957 x120'length + 360 : global
-- CHECK-NEXT:   18940..18951 x120'length : global
-- CHECK-NEXT:   18940..18944 x120 : none
-- CHECK-NEXT:   18954..18957 360 : local
-- CHECK-NEXT:   18978..19003 x120'subtype'length + 361 : unknown
-- CHECK-NEXT:   18978..18997 x120'subtype'length : unknown
-- CHECK-NEXT:   19000..19003 361 : local
-- CHECK-NEXT:   19024..19041 x121'length + 363 : global
-- CHECK-NEXT:   19024..19035 x121'length : global
-- CHECK-NEXT:   19024..19028 x121 : none
-- CHECK-NEXT:   19038..19041 363 : local
-- CHECK-NEXT:   19062..19087 x121'subtype'length + 364 : unknown
-- CHECK-NEXT:   19062..19081 x121'subtype'length : unknown
-- CHECK-NEXT:   19084..19087 364 : local
-- CHECK-NEXT:   19108..19125 x122'length + 366 : global
-- CHECK-NEXT:   19108..19119 x122'length : global
-- CHECK-NEXT:   19108..19112 x122 : unknown
-- CHECK-NEXT:   19122..19125 366 : local
-- CHECK-NEXT:   19146..19171 x122'subtype'length + 367 : unknown
-- CHECK-NEXT:   19146..19165 x122'subtype'length : unknown
-- CHECK-NEXT:   19168..19171 367 : local
-- CHECK-NEXT:   19192..19209 x123'length + 369 : global
-- CHECK-NEXT:   19192..19203 x123'length : global
-- CHECK-NEXT:   19192..19196 x123 : unknown
-- CHECK-NEXT:   19206..19209 369 : local
-- CHECK-NEXT:   19230..19255 x123'subtype'length + 370 : unknown
-- CHECK-NEXT:   19230..19249 x123'subtype'length : unknown
-- CHECK-NEXT:   19252..19255 370 : local
-- CHECK-NEXT:   19276..19293 x124'length + 372 : global
-- CHECK-NEXT:   19276..19287 x124'length : global
-- CHECK-NEXT:   19276..19280 x124 : global
-- CHECK-NEXT:   19290..19293 372 : local
-- CHECK-NEXT:   19314..19339 x124'subtype'length + 373 : unknown
-- CHECK-NEXT:   19314..19333 x124'subtype'length : unknown
-- CHECK-NEXT:   19336..19339 373 : local
-- CHECK-NEXT:   19360..19377 x125'length + 375 : global
-- CHECK-NEXT:   19360..19371 x125'length : global
-- CHECK-NEXT:   19360..19364 x125 : global
-- CHECK-NEXT:   19374..19377 375 : local
-- CHECK-NEXT:   19398..19423 x125'subtype'length + 376 : unknown
-- CHECK-NEXT:   19398..19417 x125'subtype'length : unknown
-- CHECK-NEXT:   19420..19423 376 : local
-- CHECK-NEXT:   19444..19461 x126'length + 378 : local
-- CHECK-NEXT:   19444..19455 x126'length : local
-- CHECK-NEXT:   19444..19448 x126 : unknown
-- CHECK-NEXT:   19458..19461 378 : local
-- CHECK-NEXT:   19482..19507 x126'subtype'length + 379 : local
-- CHECK-NEXT:   19482..19501 x126'subtype'length : local
-- CHECK-NEXT:   19504..19507 379 : local
-- CHECK-NEXT:   19528..19553 x126'element'length + 380 : local
-- CHECK-NEXT:   19528..19547 x126'element'length : local
-- CHECK-NEXT:   19550..19553 380 : local
-- CHECK-NEXT:   19574..19591 x127'length + 381 : global
-- CHECK-NEXT:   19574..19585 x127'length : global
-- CHECK-NEXT:   19574..19578 x127 : unknown
-- CHECK-NEXT:   19588..19591 381 : local
-- CHECK-NEXT:   19612..19637 x127'subtype'length + 382 : global
-- CHECK-NEXT:   19612..19631 x127'subtype'length : global
-- CHECK-NEXT:   19634..19637 382 : local
-- CHECK-NEXT:   19658..19683 x127'element'length + 383 : local
-- CHECK-NEXT:   19658..19677 x127'element'length : local
-- CHECK-NEXT:   19680..19683 383 : local
-- CHECK-NEXT:   19704..19721 x128'length + 384 : global
-- CHECK-NEXT:   19704..19715 x128'length : global
-- CHECK-NEXT:   19704..19708 x128 : unknown
-- CHECK-NEXT:   19718..19721 384 : local
-- CHECK-NEXT:   19742..19767 x128'subtype'length + 385 : unknown
-- CHECK-NEXT:   19742..19761 x128'subtype'length : unknown
-- CHECK-NEXT:   19764..19767 385 : local
-- CHECK-NEXT:   19788..19813 x128'element'length + 386 : unknown
-- CHECK-NEXT:   19788..19807 x128'element'length : unknown
-- CHECK-NEXT:   19810..19813 386 : local
-- CHECK-NEXT:   19834..19851 x129'length + 387 : local
-- CHECK-NEXT:   19834..19845 x129'length : local
-- CHECK-NEXT:   19834..19838 x129 : unknown
-- CHECK-NEXT:   19848..19851 387 : local
-- CHECK-NEXT:   19872..19897 x129'subtype'length + 388 : local
-- CHECK-NEXT:   19872..19891 x129'subtype'length : local
-- CHECK-NEXT:   19894..19897 388 : local
-- CHECK-NEXT:   19918..19935 x130'length + 390 : global
-- CHECK-NEXT:   19918..19929 x130'length : global
-- CHECK-NEXT:   19918..19922 x130 : unknown
-- CHECK-NEXT:   19932..19935 390 : local
-- CHECK-NEXT:   19956..19981 x130'subtype'length + 391 : global
-- CHECK-NEXT:   19956..19975 x130'subtype'length : global
-- CHECK-NEXT:   19978..19981 391 : local
-- CHECK-NEXT:   20002..20019 x131'length + 393 : global
-- CHECK-NEXT:   20002..20013 x131'length : global
-- CHECK-NEXT:   20002..20006 x131 : unknown
-- CHECK-NEXT:   20016..20019 393 : local
-- CHECK-NEXT:   20040..20065 x131'subtype'length + 394 : global
-- CHECK-NEXT:   20040..20059 x131'subtype'length : global
-- CHECK-NEXT:   20062..20065 394 : local
-- CHECK-NEXT:   20086..20103 x132'length + 396 : global
-- CHECK-NEXT:   20086..20097 x132'length : global
-- CHECK-NEXT:   20086..20090 x132 : unknown
-- CHECK-NEXT:   20100..20103 396 : local
-- CHECK-NEXT:   20124..20149 x132'subtype'length + 397 : global
-- CHECK-NEXT:   20124..20143 x132'subtype'length : global
-- CHECK-NEXT:   20146..20149 397 : local
-- CHECK-NEXT:   20170..20187 x133'length + 399 : global
-- CHECK-NEXT:   20170..20181 x133'length : global
-- CHECK-NEXT:   20170..20174 x133 : unknown
-- CHECK-NEXT:   20184..20187 399 : local
-- CHECK-NEXT:   20208..20233 x133'subtype'length + 400 : global
-- CHECK-NEXT:   20208..20227 x133'subtype'length : global
-- CHECK-NEXT:   20230..20233 400 : local
-- CHECK-NEXT:   20254..20271 x134'length + 402 : global
-- CHECK-NEXT:   20254..20265 x134'length : global
-- CHECK-NEXT:   20254..20258 x134 : unknown
-- CHECK-NEXT:   20268..20271 402 : local
-- CHECK-NEXT:   20292..20317 x134'subtype'length + 403 : global
-- CHECK-NEXT:   20292..20311 x134'subtype'length : global
-- CHECK-NEXT:   20314..20317 403 : local
-- CHECK-NEXT:   20338..20355 x135'length + 405 : global
-- CHECK-NEXT:   20338..20349 x135'length : global
-- CHECK-NEXT:   20338..20342 x135 : unknown
-- CHECK-NEXT:   20352..20355 405 : local
-- CHECK-NEXT:   20376..20401 x135'subtype'length + 406 : unknown
-- CHECK-NEXT:   20376..20395 x135'subtype'length : unknown
-- CHECK-NEXT:   20398..20401 406 : local
-- CHECK-NEXT:   20422..20439 x136'length + 408 : global
-- CHECK-NEXT:   20422..20433 x136'length : global
-- CHECK-NEXT:   20422..20426 x136 : unknown
-- CHECK-NEXT:   20436..20439 408 : local
-- CHECK-NEXT:   20460..20485 x136'subtype'length + 409 : unknown
-- CHECK-NEXT:   20460..20479 x136'subtype'length : unknown
-- CHECK-NEXT:   20482..20485 409 : local
-- CHECK-NEXT: work.gp package t.vhd
-- CHECK-NEXT:   type uu : subtype none
-- CHECK-NEXT:   type recu : subtype none
-- CHECK-NEXT:   type recb : subtype none
-- CHECK-NEXT: work.gp package body t.vhd
-- CHECK-NEXT:   286..287 x : none
-- CHECK-NEXT: t.vhd:2725..2731: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:2755..2761: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:2780..2794: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:2818..2832: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:2851..2865: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:2889..2903: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:2922..2928: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:2952..2958: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:2977..2991: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:3015..3029: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:3048..3062: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:3086..3100: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:3119..3125: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:3149..3155: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:3174..3188: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:3212..3226: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:3245..3259: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:3283..3297: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4603..4612: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4645..4654: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4674..4691: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4724..4741: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4761..4770: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4803..4812: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4832..4849: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4882..4899: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4919..4928: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4961..4970: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:4990..5007: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:5040..5057: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:5960..5973: error[DT0386]: this choice is only globally static, as the subtype of x0 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:5994..6015: error[DT0386]: this choice is only globally static, as the subtype x0'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:6078..6091: error[DT0386]: this choice is only globally static, as the subtype of x1 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:6112..6133: error[DT0386]: this choice is only globally static, as the subtype x1'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:6434..6448: error[DT0386]: this choice is only globally static, as the subtype of x4 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:6469..6491: error[DT0386]: this choice is only globally static, as the subtype x4'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:6555..6569: error[DT0386]: this choice is only globally static, as the subtype of x5 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:6590..6612: error[DT0386]: this choice is only globally static, as the subtype x5'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7160..7175: error[DT0386]: this choice is only globally static, as the subtype of x10 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7196..7219: error[DT0386]: this choice is only globally static, as the subtype x10'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7284..7299: error[DT0386]: this choice is only globally static, as the subtype of x11 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7320..7343: error[DT0386]: this choice is only globally static, as the subtype x11'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7408..7423: error[DT0386]: this choice is only globally static, as the subtype of x12 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7444..7467: error[DT0386]: this choice is only globally static, as the subtype x12'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7488..7511: error[DT0386]: this choice is only globally static, as the subtype x12'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7532..7547: error[DT0386]: this choice is only globally static, as the subtype of x13 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7568..7591: error[DT0386]: this choice is only globally static, as the subtype x13'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7612..7635: error[DT0386]: this choice is only globally static, as the subtype x13'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7656..7671: error[DT0386]: this choice is only globally static, as the subtype of x14 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7692..7715: error[DT0386]: this choice is only globally static, as the subtype x14'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7736..7759: error[DT0386]: this choice is only globally static, as the subtype x14'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7780..7795: error[DT0386]: this choice is only globally static, as the subtype of x15 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7816..7839: error[DT0386]: this choice is only globally static, as the subtype x15'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7860..7883: error[DT0386]: this choice is only globally static, as the subtype x15'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7904..7919: error[DT0386]: this choice is only globally static, as the subtype of x16 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7940..7963: error[DT0386]: this choice is only globally static, as the subtype x16'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:7984..8007: error[DT0386]: this choice is only globally static, as the subtype x16'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:8028..8043: error[DT0386]: this choice is only globally static, as the subtype of x17 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:8064..8087: error[DT0386]: this choice is only globally static, as the subtype x17'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:8108..8131: error[DT0386]: this choice is only globally static, as the subtype x17'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:8648..8663: error[DT0386]: this choice is only globally static, as the subtype of x22 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:8684..8707: error[DT0386]: this choice is only globally static, as the subtype x22'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:8772..8787: error[DT0386]: this choice is only globally static, as the subtype of x23 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:8808..8831: error[DT0386]: this choice is only globally static, as the subtype x23'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:8896..8911: error[DT0386]: this choice is only globally static, as the subtype of x24 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:9020..9035: error[DT0386]: this choice is only globally static, as the subtype of x25 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:9144..9159: error[DT0386]: this choice is only globally static, as the subtype of x26 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:9268..9283: error[DT0386]: this choice is only globally static, as the subtype of x27 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:9392..9407: error[DT0386]: this choice is only globally static, as the subtype of x28 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:9516..9531: error[DT0386]: this choice is only globally static, as the subtype of x29 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:10138..10154: error[DT0386]: this choice is only globally static, as the subtype of x34 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:10175..10199: error[DT0386]: this choice is only globally static, as the subtype x34'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:10265..10281: error[DT0386]: this choice is only globally static, as the subtype of x35 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:10302..10326: error[DT0386]: this choice is only globally static, as the subtype x35'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:10392..10408: error[DT0386]: this choice is only globally static, as the subtype of x36 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:10519..10535: error[DT0386]: this choice is only globally static, as the subtype of x37 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:10646..10662: error[DT0386]: this choice is only globally static, as the subtype of x38 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:10773..10789: error[DT0386]: this choice is only globally static, as the subtype of x39 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:10900..10916: error[DT0386]: this choice is only globally static, as the subtype of x40 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:11027..11043: error[DT0386]: this choice is only globally static, as the subtype of x41 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:11662..11678: error[DT0386]: this choice is only globally static, as the subtype of x46 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:11699..11723: error[DT0386]: this choice is only globally static, as the subtype x46'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:11789..11805: error[DT0386]: this choice is only globally static, as the subtype of x47 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:11826..11850: error[DT0386]: this choice is only globally static, as the subtype x47'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:11916..11932: error[DT0386]: this choice is only globally static, as the subtype of x48 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:12043..12059: error[DT0386]: this choice is only globally static, as the subtype of x49 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:12170..12186: error[DT0386]: this choice is only globally static, as the subtype of x50 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:12297..12313: error[DT0386]: this choice is only globally static, as the subtype of x51 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:12424..12440: error[DT0386]: this choice is only globally static, as the subtype of x52 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:12551..12567: error[DT0386]: this choice is only globally static, as the subtype of x53 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:12805..12821: error[DT0386]: this choice is only globally static, as the subtype of x55 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:13059..13075: error[DT0386]: this choice is only globally static, as the subtype of x57 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:13313..13329: error[DT0386]: this choice is only globally static, as the subtype of x59 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:14075..14091: error[DT0386]: this choice is only globally static, as the subtype of x65 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:14112..14136: error[DT0386]: this choice is only globally static, as the subtype x65'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:14329..14345: error[DT0386]: this choice is only globally static, as the subtype of x67 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:14366..14390: error[DT0386]: this choice is only globally static, as the subtype x67'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:14837..14853: error[DT0386]: this choice is only globally static, as the subtype of x71 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:14874..14898: error[DT0386]: this choice is only globally static, as the subtype x71'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:15620..15636: error[DT0386]: this choice is only globally static, as the subtype of x80 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:15657..15681: error[DT0386]: this choice is only globally static, as the subtype x80'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:15702..15718: error[DT0386]: this choice is only globally static, as the subtype of x81 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:15739..15763: error[DT0386]: this choice is only globally static, as the subtype x81'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:16276..16292: error[DT0386]: this choice is only globally static, as the subtype of x88 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:16358..16374: error[DT0386]: this choice is only globally static, as the subtype of x89 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:16440..16456: error[DT0386]: this choice is only globally static, as the subtype of x90 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:16522..16538: error[DT0386]: this choice is only globally static, as the subtype of x91 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:16932..16948: error[DT0386]: this choice is only globally static, as the subtype of x96 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:17014..17030: error[DT0386]: this choice is only globally static, as the subtype of x97 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:17096..17112: error[DT0386]: this choice is only globally static, as the subtype of x98 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:17178..17194: error[DT0386]: this choice is only globally static, as the subtype of x99 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:17596..17613: error[DT0386]: this choice is only globally static, as the subtype of x104 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:17680..17697: error[DT0386]: this choice is only globally static, as the subtype of x105 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:18016..18033: error[DT0386]: this choice is only globally static, as the subtype of x109 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:18184..18201: error[DT0386]: this choice is only globally static, as the subtype of x111 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:18940..18957: error[DT0386]: this choice is only globally static, as the subtype of x120 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:19024..19041: error[DT0386]: this choice is only globally static, as the subtype of x121 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:19108..19125: error[DT0386]: this choice is only globally static, as the subtype of x122 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:19192..19209: error[DT0386]: this choice is only globally static, as the subtype of x123 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:19276..19293: error[DT0386]: this choice is only globally static, as the subtype of x124 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:19360..19377: error[DT0386]: this choice is only globally static, as the subtype of x125 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:19574..19591: error[DT0386]: this choice is only globally static, as the subtype of x127 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:19612..19637: error[DT0386]: this choice is only globally static, as the subtype x127'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:19704..19721: error[DT0386]: this choice is only globally static, as the subtype of x128 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:19918..19935: error[DT0386]: this choice is only globally static, as the subtype of x130 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:19956..19981: error[DT0386]: this choice is only globally static, as the subtype x130'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:20002..20019: error[DT0386]: this choice is only globally static, as the subtype of x131 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:20040..20065: error[DT0386]: this choice is only globally static, as the subtype x131'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:20086..20103: error[DT0386]: this choice is only globally static, as the subtype of x132 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:20124..20149: error[DT0386]: this choice is only globally static, as the subtype x132'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:20170..20187: error[DT0386]: this choice is only globally static, as the subtype of x133 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:20208..20233: error[DT0386]: this choice is only globally static, as the subtype x133'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:20254..20271: error[DT0386]: this choice is only globally static, as the subtype of x134 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:20292..20317: error[DT0386]: this choice is only globally static, as the subtype x134'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:20338..20355: error[DT0386]: this choice is only globally static, as the subtype of x135 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:20422..20439: error[DT0386]: this choice is only globally static, as the subtype of x136 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  type uu is array (natural range <>) of bit_vector;
  type recu is record f : uu; end record;
  type recb is record b : bit_vector; end record;
  function fn (x : natural) return natural;
end;
package body gp is
  function fn (x : natural) return natural is begin return x; end;
end;
use work.gp.all;
entity gen is
  generic (g : natural := 3; gr : recb := (b => "0101"));
  port (pr : in recu; pb : in recb; pu : in uu);
end;
architecture a of gen is
  constant cg : uu(0 to g)(3 downto 0) := (others => x"0");
  constant cl : uu(0 to 1)(3 downto 0) := (others => x"0");
  constant ce : uu(0 to 1)(g downto 0) := (others => (others => '0'));
  constant cru : recu := (f => (0 => x"0"));
  constant crg : recb := (b => (0 to g => '0'));
  signal sr : recu(f(0 to g)(3 downto 0));
  signal sl : recu(f(0 to 1)(3 downto 0));
  signal su : uu(0 to 1)(3 downto 0);
  type acu is access uu;
  type acl is access uu(0 to 1)(3 downto 0);
  type acg is access uu(0 to g)(3 downto 0);
begin
  process
    variable n : integer := 0;
    variable vu : acu;
    variable vl : acl;
    variable vg : acg;
    alias x0 is cg;
    alias x1 : uu is cg;
    alias x2 is cg(0 to 1);
    alias x3 : uu is cg(0 to 1);
    alias x4 is cg(0 to g);
    alias x5 : uu is cg(0 to g);
    alias x6 is cl;
    alias x7 : uu is cl;
    alias x8 is cl(0 to 1);
    alias x9 : uu is cl(0 to 1);
    alias x10 is cl(0 to g);
    alias x11 : uu is cl(0 to g);
    alias x12 is ce;
    alias x13 : uu is ce;
    alias x14 is ce(0 to 1);
    alias x15 : uu is ce(0 to 1);
    alias x16 is ce(0 to g);
    alias x17 : uu is ce(0 to g);
    alias x18 is cru.f;
    alias x19 : uu is cru.f;
    alias x20 is cru.f(0 to 1);
    alias x21 : uu is cru.f(0 to 1);
    alias x22 is cru.f(0 to g);
    alias x23 : uu is cru.f(0 to g);
    alias x24 is sr.f;
    alias x25 : uu is sr.f;
    alias x26 is sr.f(0 to 1);
    alias x27 : uu is sr.f(0 to 1);
    alias x28 is sr.f(0 to g);
    alias x29 : uu is sr.f(0 to g);
    alias x30 is sl.f;
    alias x31 : uu is sl.f;
    alias x32 is sl.f(0 to 1);
    alias x33 : uu is sl.f(0 to 1);
    alias x34 is sl.f(0 to g);
    alias x35 : uu is sl.f(0 to g);
    alias x36 is pr.f;
    alias x37 : uu is pr.f;
    alias x38 is pr.f(0 to 1);
    alias x39 : uu is pr.f(0 to 1);
    alias x40 is pr.f(0 to g);
    alias x41 : uu is pr.f(0 to g);
    alias x42 is su;
    alias x43 : uu is su;
    alias x44 is su(0 to 1);
    alias x45 : uu is su(0 to 1);
    alias x46 is su(0 to g);
    alias x47 : uu is su(0 to g);
    alias x48 is pu;
    alias x49 : uu is pu;
    alias x50 is pu(0 to 1);
    alias x51 : uu is pu(0 to 1);
    alias x52 is pu(0 to g);
    alias x53 : uu is pu(0 to g);
    alias x54 is vu.all;
    alias x55 : uu is vu.all;
    alias x56 is vu.all(0 to 1);
    alias x57 : uu is vu.all(0 to 1);
    alias x58 is vu.all(0 to g);
    alias x59 : uu is vu.all(0 to g);
    alias x60 is vl.all;
    alias x61 : uu is vl.all;
    alias x62 is vl.all(0 to 1);
    alias x63 : uu is vl.all(0 to 1);
    alias x64 is vl.all(0 to g);
    alias x65 : uu is vl.all(0 to g);
    alias x66 is vg.all;
    alias x67 : uu is vg.all;
    alias x68 is vg.all(0 to 1);
    alias x69 : uu is vg.all(0 to 1);
    alias x70 is vg.all(0 to g);
    alias x71 : uu is vg.all(0 to g);
    alias x72 is cg(1);
    alias x73 : bit_vector is cg(1);
    alias x74 is cg(1)(0 to 1);
    alias x75 : bit_vector is cg(1)(0 to 1);
    alias x76 is cl(1);
    alias x77 : bit_vector is cl(1);
    alias x78 is cl(1)(0 to 1);
    alias x79 : bit_vector is cl(1)(0 to 1);
    alias x80 is ce(1);
    alias x81 : bit_vector is ce(1);
    alias x82 is ce(1)(0 to 1);
    alias x83 : bit_vector is ce(1)(0 to 1);
    alias x84 is cru.f(1);
    alias x85 : bit_vector is cru.f(1);
    alias x86 is cru.f(1)(0 to 1);
    alias x87 : bit_vector is cru.f(1)(0 to 1);
    alias x88 is sr.f(1);
    alias x89 : bit_vector is sr.f(1);
    alias x90 is sr.f(1)(0 to 1);
    alias x91 : bit_vector is sr.f(1)(0 to 1);
    alias x92 is sl.f(1);
    alias x93 : bit_vector is sl.f(1);
    alias x94 is sl.f(1)(0 to 1);
    alias x95 : bit_vector is sl.f(1)(0 to 1);
    alias x96 is pr.f(1);
    alias x97 : bit_vector is pr.f(1);
    alias x98 is pr.f(1)(0 to 1);
    alias x99 : bit_vector is pr.f(1)(0 to 1);
    alias x100 is su(1);
    alias x101 : bit_vector is su(1);
    alias x102 is su(1)(0 to 1);
    alias x103 : bit_vector is su(1)(0 to 1);
    alias x104 is pu(1);
    alias x105 : bit_vector is pu(1);
    alias x106 is pu(1)(0 to 1);
    alias x107 : bit_vector is pu(1)(0 to 1);
    alias x108 is vu.all(1);
    alias x109 : bit_vector is vu.all(1);
    alias x110 is vu.all(1)(0 to 1);
    alias x111 : bit_vector is vu.all(1)(0 to 1);
    alias x112 is vl.all(1);
    alias x113 : bit_vector is vl.all(1);
    alias x114 is vl.all(1)(0 to 1);
    alias x115 : bit_vector is vl.all(1)(0 to 1);
    alias x116 is vg.all(1);
    alias x117 : bit_vector is vg.all(1);
    alias x118 is vg.all(1)(0 to 1);
    alias x119 : bit_vector is vg.all(1)(0 to 1);
    alias x120 is pb.b;
    alias x121 : bit_vector is pb.b;
    alias x122 is gr.b;
    alias x123 : bit_vector is gr.b;
    alias x124 is crg.b;
    alias x125 : bit_vector is crg.b;
    alias x126 is <<signal .gen.su : uu(0 to 1)(3 downto 0)>>;
    alias x127 is <<signal .gen.su : uu(0 to g)(3 downto 0)>>;
    alias x128 is <<signal .gen.su : uu>>;
    alias x129 is <<signal .gen.q : bit_vector(3 downto 0)>>;
    alias x130 is <<signal .gen.q : bit_vector(g downto 0)>>;
    alias x131 is <<signal .gen.q : bit_vector(g - 1 downto 0)>>;
    alias x132 is <<signal .gen.q : bit_vector(fn(g) downto 0)>>;
    alias x133 is <<signal .gen.q : bit_vector(fn(3) downto 0)>>;
    alias x134 is <<signal .gen.q : bit_vector(integer(g) downto 0)>>;
    alias x135 is <<signal .gen.q : bit_vector(crg.b'high downto 0)>>;
    alias x136 is <<signal .gen.q : bit_vector>>;
  begin
    case n is
      when x0'length + 0 => null;
      when x0'subtype'length + 1 => null;
      when x0'element'length + 2 => null;
      when x1'length + 3 => null;
      when x1'subtype'length + 4 => null;
      when x1'element'length + 5 => null;
      when x2'length + 6 => null;
      when x2'subtype'length + 7 => null;
      when x2'element'length + 8 => null;
      when x3'length + 9 => null;
      when x3'subtype'length + 10 => null;
      when x3'element'length + 11 => null;
      when x4'length + 12 => null;
      when x4'subtype'length + 13 => null;
      when x4'element'length + 14 => null;
      when x5'length + 15 => null;
      when x5'subtype'length + 16 => null;
      when x5'element'length + 17 => null;
      when x6'length + 18 => null;
      when x6'subtype'length + 19 => null;
      when x6'element'length + 20 => null;
      when x7'length + 21 => null;
      when x7'subtype'length + 22 => null;
      when x7'element'length + 23 => null;
      when x8'length + 24 => null;
      when x8'subtype'length + 25 => null;
      when x8'element'length + 26 => null;
      when x9'length + 27 => null;
      when x9'subtype'length + 28 => null;
      when x9'element'length + 29 => null;
      when x10'length + 30 => null;
      when x10'subtype'length + 31 => null;
      when x10'element'length + 32 => null;
      when x11'length + 33 => null;
      when x11'subtype'length + 34 => null;
      when x11'element'length + 35 => null;
      when x12'length + 36 => null;
      when x12'subtype'length + 37 => null;
      when x12'element'length + 38 => null;
      when x13'length + 39 => null;
      when x13'subtype'length + 40 => null;
      when x13'element'length + 41 => null;
      when x14'length + 42 => null;
      when x14'subtype'length + 43 => null;
      when x14'element'length + 44 => null;
      when x15'length + 45 => null;
      when x15'subtype'length + 46 => null;
      when x15'element'length + 47 => null;
      when x16'length + 48 => null;
      when x16'subtype'length + 49 => null;
      when x16'element'length + 50 => null;
      when x17'length + 51 => null;
      when x17'subtype'length + 52 => null;
      when x17'element'length + 53 => null;
      when x18'length + 54 => null;
      when x18'subtype'length + 55 => null;
      when x18'element'length + 56 => null;
      when x19'length + 57 => null;
      when x19'subtype'length + 58 => null;
      when x19'element'length + 59 => null;
      when x20'length + 60 => null;
      when x20'subtype'length + 61 => null;
      when x20'element'length + 62 => null;
      when x21'length + 63 => null;
      when x21'subtype'length + 64 => null;
      when x21'element'length + 65 => null;
      when x22'length + 66 => null;
      when x22'subtype'length + 67 => null;
      when x22'element'length + 68 => null;
      when x23'length + 69 => null;
      when x23'subtype'length + 70 => null;
      when x23'element'length + 71 => null;
      when x24'length + 72 => null;
      when x24'subtype'length + 73 => null;
      when x24'element'length + 74 => null;
      when x25'length + 75 => null;
      when x25'subtype'length + 76 => null;
      when x25'element'length + 77 => null;
      when x26'length + 78 => null;
      when x26'subtype'length + 79 => null;
      when x26'element'length + 80 => null;
      when x27'length + 81 => null;
      when x27'subtype'length + 82 => null;
      when x27'element'length + 83 => null;
      when x28'length + 84 => null;
      when x28'subtype'length + 85 => null;
      when x28'element'length + 86 => null;
      when x29'length + 87 => null;
      when x29'subtype'length + 88 => null;
      when x29'element'length + 89 => null;
      when x30'length + 90 => null;
      when x30'subtype'length + 91 => null;
      when x30'element'length + 92 => null;
      when x31'length + 93 => null;
      when x31'subtype'length + 94 => null;
      when x31'element'length + 95 => null;
      when x32'length + 96 => null;
      when x32'subtype'length + 97 => null;
      when x32'element'length + 98 => null;
      when x33'length + 99 => null;
      when x33'subtype'length + 100 => null;
      when x33'element'length + 101 => null;
      when x34'length + 102 => null;
      when x34'subtype'length + 103 => null;
      when x34'element'length + 104 => null;
      when x35'length + 105 => null;
      when x35'subtype'length + 106 => null;
      when x35'element'length + 107 => null;
      when x36'length + 108 => null;
      when x36'subtype'length + 109 => null;
      when x36'element'length + 110 => null;
      when x37'length + 111 => null;
      when x37'subtype'length + 112 => null;
      when x37'element'length + 113 => null;
      when x38'length + 114 => null;
      when x38'subtype'length + 115 => null;
      when x38'element'length + 116 => null;
      when x39'length + 117 => null;
      when x39'subtype'length + 118 => null;
      when x39'element'length + 119 => null;
      when x40'length + 120 => null;
      when x40'subtype'length + 121 => null;
      when x40'element'length + 122 => null;
      when x41'length + 123 => null;
      when x41'subtype'length + 124 => null;
      when x41'element'length + 125 => null;
      when x42'length + 126 => null;
      when x42'subtype'length + 127 => null;
      when x42'element'length + 128 => null;
      when x43'length + 129 => null;
      when x43'subtype'length + 130 => null;
      when x43'element'length + 131 => null;
      when x44'length + 132 => null;
      when x44'subtype'length + 133 => null;
      when x44'element'length + 134 => null;
      when x45'length + 135 => null;
      when x45'subtype'length + 136 => null;
      when x45'element'length + 137 => null;
      when x46'length + 138 => null;
      when x46'subtype'length + 139 => null;
      when x46'element'length + 140 => null;
      when x47'length + 141 => null;
      when x47'subtype'length + 142 => null;
      when x47'element'length + 143 => null;
      when x48'length + 144 => null;
      when x48'subtype'length + 145 => null;
      when x48'element'length + 146 => null;
      when x49'length + 147 => null;
      when x49'subtype'length + 148 => null;
      when x49'element'length + 149 => null;
      when x50'length + 150 => null;
      when x50'subtype'length + 151 => null;
      when x50'element'length + 152 => null;
      when x51'length + 153 => null;
      when x51'subtype'length + 154 => null;
      when x51'element'length + 155 => null;
      when x52'length + 156 => null;
      when x52'subtype'length + 157 => null;
      when x52'element'length + 158 => null;
      when x53'length + 159 => null;
      when x53'subtype'length + 160 => null;
      when x53'element'length + 161 => null;
      when x54'length + 162 => null;
      when x54'subtype'length + 163 => null;
      when x54'element'length + 164 => null;
      when x55'length + 165 => null;
      when x55'subtype'length + 166 => null;
      when x55'element'length + 167 => null;
      when x56'length + 168 => null;
      when x56'subtype'length + 169 => null;
      when x56'element'length + 170 => null;
      when x57'length + 171 => null;
      when x57'subtype'length + 172 => null;
      when x57'element'length + 173 => null;
      when x58'length + 174 => null;
      when x58'subtype'length + 175 => null;
      when x58'element'length + 176 => null;
      when x59'length + 177 => null;
      when x59'subtype'length + 178 => null;
      when x59'element'length + 179 => null;
      when x60'length + 180 => null;
      when x60'subtype'length + 181 => null;
      when x60'element'length + 182 => null;
      when x61'length + 183 => null;
      when x61'subtype'length + 184 => null;
      when x61'element'length + 185 => null;
      when x62'length + 186 => null;
      when x62'subtype'length + 187 => null;
      when x62'element'length + 188 => null;
      when x63'length + 189 => null;
      when x63'subtype'length + 190 => null;
      when x63'element'length + 191 => null;
      when x64'length + 192 => null;
      when x64'subtype'length + 193 => null;
      when x64'element'length + 194 => null;
      when x65'length + 195 => null;
      when x65'subtype'length + 196 => null;
      when x65'element'length + 197 => null;
      when x66'length + 198 => null;
      when x66'subtype'length + 199 => null;
      when x66'element'length + 200 => null;
      when x67'length + 201 => null;
      when x67'subtype'length + 202 => null;
      when x67'element'length + 203 => null;
      when x68'length + 204 => null;
      when x68'subtype'length + 205 => null;
      when x68'element'length + 206 => null;
      when x69'length + 207 => null;
      when x69'subtype'length + 208 => null;
      when x69'element'length + 209 => null;
      when x70'length + 210 => null;
      when x70'subtype'length + 211 => null;
      when x70'element'length + 212 => null;
      when x71'length + 213 => null;
      when x71'subtype'length + 214 => null;
      when x71'element'length + 215 => null;
      when x72'length + 216 => null;
      when x72'subtype'length + 217 => null;
      when x73'length + 219 => null;
      when x73'subtype'length + 220 => null;
      when x74'length + 222 => null;
      when x74'subtype'length + 223 => null;
      when x75'length + 225 => null;
      when x75'subtype'length + 226 => null;
      when x76'length + 228 => null;
      when x76'subtype'length + 229 => null;
      when x77'length + 231 => null;
      when x77'subtype'length + 232 => null;
      when x78'length + 234 => null;
      when x78'subtype'length + 235 => null;
      when x79'length + 237 => null;
      when x79'subtype'length + 238 => null;
      when x80'length + 240 => null;
      when x80'subtype'length + 241 => null;
      when x81'length + 243 => null;
      when x81'subtype'length + 244 => null;
      when x82'length + 246 => null;
      when x82'subtype'length + 247 => null;
      when x83'length + 249 => null;
      when x83'subtype'length + 250 => null;
      when x84'length + 252 => null;
      when x84'subtype'length + 253 => null;
      when x85'length + 255 => null;
      when x85'subtype'length + 256 => null;
      when x86'length + 258 => null;
      when x86'subtype'length + 259 => null;
      when x87'length + 261 => null;
      when x87'subtype'length + 262 => null;
      when x88'length + 264 => null;
      when x88'subtype'length + 265 => null;
      when x89'length + 267 => null;
      when x89'subtype'length + 268 => null;
      when x90'length + 270 => null;
      when x90'subtype'length + 271 => null;
      when x91'length + 273 => null;
      when x91'subtype'length + 274 => null;
      when x92'length + 276 => null;
      when x92'subtype'length + 277 => null;
      when x93'length + 279 => null;
      when x93'subtype'length + 280 => null;
      when x94'length + 282 => null;
      when x94'subtype'length + 283 => null;
      when x95'length + 285 => null;
      when x95'subtype'length + 286 => null;
      when x96'length + 288 => null;
      when x96'subtype'length + 289 => null;
      when x97'length + 291 => null;
      when x97'subtype'length + 292 => null;
      when x98'length + 294 => null;
      when x98'subtype'length + 295 => null;
      when x99'length + 297 => null;
      when x99'subtype'length + 298 => null;
      when x100'length + 300 => null;
      when x100'subtype'length + 301 => null;
      when x101'length + 303 => null;
      when x101'subtype'length + 304 => null;
      when x102'length + 306 => null;
      when x102'subtype'length + 307 => null;
      when x103'length + 309 => null;
      when x103'subtype'length + 310 => null;
      when x104'length + 312 => null;
      when x104'subtype'length + 313 => null;
      when x105'length + 315 => null;
      when x105'subtype'length + 316 => null;
      when x106'length + 318 => null;
      when x106'subtype'length + 319 => null;
      when x107'length + 321 => null;
      when x107'subtype'length + 322 => null;
      when x108'length + 324 => null;
      when x108'subtype'length + 325 => null;
      when x109'length + 327 => null;
      when x109'subtype'length + 328 => null;
      when x110'length + 330 => null;
      when x110'subtype'length + 331 => null;
      when x111'length + 333 => null;
      when x111'subtype'length + 334 => null;
      when x112'length + 336 => null;
      when x112'subtype'length + 337 => null;
      when x113'length + 339 => null;
      when x113'subtype'length + 340 => null;
      when x114'length + 342 => null;
      when x114'subtype'length + 343 => null;
      when x115'length + 345 => null;
      when x115'subtype'length + 346 => null;
      when x116'length + 348 => null;
      when x116'subtype'length + 349 => null;
      when x117'length + 351 => null;
      when x117'subtype'length + 352 => null;
      when x118'length + 354 => null;
      when x118'subtype'length + 355 => null;
      when x119'length + 357 => null;
      when x119'subtype'length + 358 => null;
      when x120'length + 360 => null;
      when x120'subtype'length + 361 => null;
      when x121'length + 363 => null;
      when x121'subtype'length + 364 => null;
      when x122'length + 366 => null;
      when x122'subtype'length + 367 => null;
      when x123'length + 369 => null;
      when x123'subtype'length + 370 => null;
      when x124'length + 372 => null;
      when x124'subtype'length + 373 => null;
      when x125'length + 375 => null;
      when x125'subtype'length + 376 => null;
      when x126'length + 378 => null;
      when x126'subtype'length + 379 => null;
      when x126'element'length + 380 => null;
      when x127'length + 381 => null;
      when x127'subtype'length + 382 => null;
      when x127'element'length + 383 => null;
      when x128'length + 384 => null;
      when x128'subtype'length + 385 => null;
      when x128'element'length + 386 => null;
      when x129'length + 387 => null;
      when x129'subtype'length + 388 => null;
      when x130'length + 390 => null;
      when x130'subtype'length + 391 => null;
      when x131'length + 393 => null;
      when x131'subtype'length + 394 => null;
      when x132'length + 396 => null;
      when x132'subtype'length + 397 => null;
      when x133'length + 399 => null;
      when x133'subtype'length + 400 => null;
      when x134'length + 402 => null;
      when x134'subtype'length + 403 => null;
      when x135'length + 405 => null;
      when x135'subtype'length + 406 => null;
      when x136'length + 408 => null;
      when x136'subtype'length + 409 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
