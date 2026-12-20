package mailbox_pkg is
  type mailbox is protected
    procedure put(message : integer);
    impure function get return integer;
    impure function empty return boolean;
  end protected mailbox;
end package mailbox_pkg;

package body mailbox_pkg is
  type mailbox is protected body
    type slot_array is array (0 to 7) of integer;
    variable slots : slot_array := (others => 0);
    variable rd, wr : natural range 0 to 7 := 0;
    variable used : natural range 0 to 8 := 0;

    procedure put(msg : integer) is
    begin
      slots(wr) := msg;
      wr := (wr + 1) mod 8;
      used := used + 1;
    end procedure;

    impure function get return integer is
      variable m : integer;
    begin
      m := slots(rd);
      rd := (rd + 1) mod 8;
      used := used - 1;
      return m;
    end function;

    impure function empty return boolean is
    begin
      return used = 0;
    end function;
  end protected body mailbox;
end package body mailbox_pkg;
