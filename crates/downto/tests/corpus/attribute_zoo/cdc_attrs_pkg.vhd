package cdc_attrs_pkg is
  attribute clock_domain : string;
  attribute async_reg    : boolean;
  attribute max_fanout   : natural;
  attribute keep         : boolean;
  attribute fsm_encoding : string;
  attribute owner        : string;
  attribute stage_count  : positive;

  type sync_state_t is (idle, capture, settle, deliver);
  attribute fsm_encoding of sync_state_t : type is "gray";

  constant DEFAULT_STAGES : positive := 2;
  attribute owner of DEFAULT_STAGES : constant is "infrastructure";
end package cdc_attrs_pkg;
