# Associations

Manage relationships between CRM objects.

Associations link related records together, such as contacts to companies or deals to contacts.

## Commands

### associations list

List associations between two object types.

```bash
hubspot crm associations list <FROM_TYPE> <TO_TYPE> <FROM_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `FROM_TYPE` | Source object type |
| `TO_TYPE` | Target object type |
| `FROM_ID` | ID of the source record |

**Options:**

| Option | Description |
|--------|-------------|
| `--limit` | Maximum results |
| `--after` | Pagination cursor |

**Examples:**

```bash
# List companies associated with a contact
hubspot crm associations list contacts companies 12345

# List contacts associated with a deal
hubspot crm associations list deals contacts 67890
```

**Response:**

```json
{
  "success": true,
  "data": [
    {
      "id": "98765",
      "type": "contact_to_company"
    }
  ]
}
```

### associations create

Create an association between two records.

```bash
hubspot crm associations create <FROM_TYPE> <TO_TYPE> <FROM_ID> <TO_ID> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `FROM_TYPE` | Source object type |
| `TO_TYPE` | Target object type |
| `FROM_ID` | ID of the source record |
| `TO_ID` | ID of the target record |

**Options:**

| Option | Description |
|--------|-------------|
| `--type` | Association type ID (optional) |

**Examples:**

```bash
# Associate a contact with a company
hubspot crm associations create contacts companies 12345 98765

# Associate a deal with a contact
hubspot crm associations create deals contacts 67890 12345
```

### associations delete

Remove an association between two records.

```bash
hubspot crm associations delete <FROM_TYPE> <TO_TYPE> <FROM_ID> <TO_ID>
```

**Examples:**

```bash
# Remove contact-company association
hubspot crm associations delete contacts companies 12345 98765
```

## Common Association Types

### Contact Associations

| From | To | Description |
|------|-------|-------------|
| contacts | companies | Contact works at company |
| contacts | deals | Contact is involved in deal |
| contacts | tickets | Contact submitted ticket |

### Company Associations

| From | To | Description |
|------|-------|-------------|
| companies | contacts | Company has contact |
| companies | deals | Company has deal |
| companies | companies | Parent/child companies |

### Deal Associations

| From | To | Description |
|------|-------|-------------|
| deals | contacts | Deal involves contact |
| deals | companies | Deal is with company |
| deals | line_items | Deal contains line item |

## Discovering Association Types

Use the discover command to find available association types:

```bash
hubspot discover associations contacts companies
```

**Response:**

```json
{
  "success": true,
  "data": [
    {
      "id": "1",
      "label": "Primary",
      "name": "contact_to_company"
    },
    {
      "id": "279",
      "label": "Previous employer",
      "name": "contact_to_company_unlabeled"
    }
  ]
}
```

## Bulk Association Operations

### Associate Multiple Records

```bash
# Create associations in a loop (bash example)
for contact_id in 123 456 789; do
  hubspot crm associations create contacts companies $contact_id 98765
done
```

### List All Associated Records

```bash
# Get all contacts for a company
hubspot crm associations list companies contacts 98765 --limit 100

# Then fetch contact details
hubspot crm contacts get 12345
```

## Association Labels

Some association types support labels to specify the relationship:

- **Primary** - Main relationship (e.g., primary company)
- **Secondary** - Additional relationship
- **Custom labels** - Defined in HubSpot settings

When creating associations with specific labels, use the `--type` option with the association type ID.
