# Deals

Manage deal (opportunity) records in HubSpot CRM.

## Commands

### deals list

List deals with pagination.

```bash
hubspot crm deals list [OPTIONS]
```

**Options:**

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--limit` | `-l` | Maximum results (above 100 pages automatically) | 10 |
| `--all` | | Follow cursors and return every result | |
| `--after` | | Pagination cursor | |
| `--properties` | `-P` | Properties to include | |
| `--archived` | | Include archived deals | false |

**Examples:**

```bash
# List deals
hubspot crm deals list

# List with specific properties
hubspot crm deals list -P dealname,amount,dealstage,closedate
```

### deals get

Get a single deal by ID.

```bash
hubspot crm deals get <ID> [OPTIONS]
```

**Options:**

| Option | Short | Description |
|--------|-------|-------------|
| `--properties` | `-P` | Properties to include |

**Examples:**

```bash
hubspot crm deals get 12345
hubspot crm deals get 12345 -P dealname,amount,dealstage,pipeline
```

### deals create

Create a new deal.

```bash
hubspot crm deals create [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--dealname` | Deal name |
| `--amount` | Deal amount |
| `--dealstage` | Deal stage ID |
| `--pipeline` | Pipeline ID |
| `--closedate` | Expected close date (YYYY-MM-DD) |
| `--properties` | Additional properties as JSON |

**Examples:**

```bash
# Create a basic deal
hubspot crm deals create \
  --dealname "Enterprise License" \
  --amount 50000

# Create with stage and pipeline
hubspot crm deals create \
  --dealname "Q1 Renewal" \
  --amount 25000 \
  --dealstage "contractsent" \
  --closedate "2024-03-31"

# Create with all properties as JSON
hubspot crm deals create \
  --properties '{"dealname":"Big Deal","amount":"100000","dealstage":"qualifiedtobuy","pipeline":"default"}'
```

### deals update

Update an existing deal.

```bash
hubspot crm deals update <ID> --properties <JSON>
```

**Examples:**

```bash
# Update deal stage
hubspot crm deals update 12345 \
  --properties '{"dealstage":"closedwon"}'

# Update amount and close date
hubspot crm deals update 12345 \
  --properties '{"amount":"75000","closedate":"2024-04-15"}'
```

### deals delete

Delete a deal.

```bash
hubspot crm deals delete <ID> [--yes]
```

### deals search

Search for deals.

```bash
hubspot crm deals search [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--query` | Simple search query |
| `--filter-groups` | JSON filter groups |
| `--properties` | Properties to return |
| `--limit` | Maximum results |
| `--after` | Pagination cursor |
| `--sort` | Sort field and direction |

**Examples:**

```bash
# Search by name
hubspot crm deals search --query "Enterprise"

# Find deals over $50,000
hubspot crm deals search \
  --filter-groups '[{"filters":[{"propertyName":"amount","operator":"GTE","value":"50000"}]}]'

# Find deals closing this month
hubspot crm deals search \
  --filter-groups '[{"filters":[{"propertyName":"closedate","operator":"GTE","value":"2024-01-01"},{"propertyName":"closedate","operator":"LTE","value":"2024-01-31"}]}]' \
  --sort "amount:desc"
```

## Common Properties

| Property | Description |
|----------|-------------|
| `dealname` | Deal name |
| `amount` | Deal value |
| `dealstage` | Current stage |
| `pipeline` | Pipeline ID |
| `closedate` | Expected close date |
| `hubspot_owner_id` | Deal owner |
| `dealtype` | Deal type |
| `createdate` | Creation timestamp |

## Deal Stages

Common default deal stages:

| Stage ID | Display Name |
|----------|--------------|
| `appointmentscheduled` | Appointment Scheduled |
| `qualifiedtobuy` | Qualified To Buy |
| `presentationscheduled` | Presentation Scheduled |
| `decisionmakerboughtin` | Decision Maker Bought-In |
| `contractsent` | Contract Sent |
| `closedwon` | Closed Won |
| `closedlost` | Closed Lost |

Use `hubspot discover pipelines deals` to see available pipelines and stages.
