-- Translation lookaside buffer types. A superpage entry stores its
-- virtual page number with don't-care bits, so that the matching equality
-- operator ignores the in-page part of the number.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package tlb_pkg is
  subtype vaddr_t is std_ulogic_vector(31 downto 0);
  subtype vpn_t is std_ulogic_vector(19 downto 0);
  subtype asid_t is natural range 0 to 255;

  type page_size_t is (page_4k, page_2m);
  type access_kind_t is (acc_load, acc_store, acc_fetch);
  type fault_t is (fault_none, fault_miss, fault_read, fault_write, fault_exec, fault_user);

  type perm_t is record
    read  : boolean;
    write : boolean;
    exec  : boolean;
    user  : boolean;
  end record perm_t;

  type tlb_entry_t is record
    valid  : boolean;
    global : boolean;
    asid   : asid_t;
    vpn    : vpn_t;
    ppn    : vpn_t;
    size   : page_size_t;
    perm   : perm_t;
  end record tlb_entry_t;

  type tlb_array is array (natural range <>) of tlb_entry_t;

  constant NO_PERM    : perm_t := (others => false);
  constant ALL_PERM   : perm_t := (others => true);
  constant EMPTY_ENTRY : tlb_entry_t := (
    valid => false, global => false, asid => 0, vpn => (others => '0'),
    ppn => (others => '0'), size => page_4k, perm => NO_PERM);

  constant SUPER_BITS : natural := 9;

  function make_entry(asid   : asid_t;
                      va     : vaddr_t;
                      pa     : vaddr_t;
                      size   : page_size_t := page_4k;
                      perm   : perm_t := ALL_PERM;
                      global : boolean := false) return tlb_entry_t;

  function matches(e : tlb_entry_t; asid : asid_t; va : vaddr_t) return boolean;
  function physical(e : tlb_entry_t; va : vaddr_t) return vaddr_t;
  function check(perm : perm_t; kind : access_kind_t; user_mode : boolean) return fault_t;
  function to_string(p : perm_t) return string;
end package tlb_pkg;

package body tlb_pkg is
  function make_entry(asid   : asid_t;
                      va     : vaddr_t;
                      pa     : vaddr_t;
                      size   : page_size_t := page_4k;
                      perm   : perm_t := ALL_PERM;
                      global : boolean := false) return tlb_entry_t is
    variable e : tlb_entry_t := EMPTY_ENTRY;
  begin
    e := (valid => true, global => global, asid => asid, vpn => va(31 downto 12),
          ppn => pa(31 downto 12), size => size, perm => perm);
    if size = page_2m then
      e.vpn(SUPER_BITS - 1 downto 0) := (others => '-');
      e.ppn(SUPER_BITS - 1 downto 0) := (others => '0');
    end if;
    return e;
  end function make_entry;

  function matches(e : tlb_entry_t; asid : asid_t; va : vaddr_t) return boolean is
  begin
    return e.valid and (e.global or e.asid = asid) and (va(31 downto 12) ?= e.vpn) = '1';
  end function matches;

  function physical(e : tlb_entry_t; va : vaddr_t) return vaddr_t is
  begin
    case e.size is
      when page_4k =>
        return e.ppn & va(11 downto 0);
      when page_2m =>
        return e.ppn(19 downto SUPER_BITS) & va(SUPER_BITS + 11 downto 0);
    end case;
  end function physical;

  function check(perm : perm_t; kind : access_kind_t; user_mode : boolean) return fault_t is
  begin
    if user_mode and not perm.user then
      return fault_user;
    end if;
    case kind is
      when acc_load  => if not perm.read then return fault_read; end if;
      when acc_store => if not perm.write then return fault_write; end if;
      when acc_fetch => if not perm.exec then return fault_exec; end if;
    end case;
    return fault_none;
  end function check;

  function to_string(p : perm_t) return string is
    function flag(b : boolean; c : character) return character is
    begin
      if b then
        return c;
      end if;
      return '-';
    end function flag;
  begin
    return (flag(p.read, 'r'), flag(p.write, 'w'), flag(p.exec, 'x'), flag(p.user, 'u'));
  end function to_string;
end package body tlb_pkg;
