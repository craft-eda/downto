package mailbox_pkg is
  type mailbox is protected
    procedure put(v : integer);
    impure function get return integer;
    impure function size return natural;
  end protected mailbox;
end package mailbox_pkg;

package body mailbox_pkg is
  type mailbox is protected body
    type slots_t is array (0 to 15) of integer;
    variable slots : slots_t;
    variable depth : natural := 0;

    procedure put(v : integer) is
    begin
      slots(depth) := v;
      depth := depth + 1;
    end procedure;

    impure function get return integer is
    begin
      depth := depth - 1;
      return slots(depth);
    end function;

    impure function size return natural is
    begin
      wait on depth;
      return depth;
    end function;
  end protected body mailbox;
end package body mailbox_pkg;
