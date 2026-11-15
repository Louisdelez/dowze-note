# Encre server emails (English). Written for Encre.
# Each template: <name>-subject, <name>-body (text, paragraphs separated by a blank line),
# <name>-action (button label, optional). The server adds the link and the footer.

mail-greeting = Hello,
mail-greeting-named = Hello { $name },
mail-footer = Encre sent you this email about your account. If you didn't request it, you can ignore it.
mail-link-fallback = If the button doesn't work, paste this link into your browser:

sign-in-subject = Your Encre sign-in link
sign-in-body = Here is the link you asked for to sign in to Encre. It works once and expires in 15 minutes.
sign-in-action = Sign in

verify-email-subject = Confirm your email address
verify-email-body = Confirm this address to finish setting up your Encre account.
verify-email-action = Confirm address

password-reset-subject = Choose a new password
password-reset-body = You asked to change the password of your Encre account. Use the link below to choose a new one.
password-reset-action = Choose a password

recovery-email-subject = Confirm your recovery address
recovery-email-body = This address was added as the recovery address of an Encre account. Confirm it so it can be used to recover access if needed.
recovery-email-action = Confirm

deletion-scheduled-subject = Your Encre account is scheduled for deletion
deletion-scheduled-body =
    Your account and all its data will be permanently erased on { $date }.

    Changed your mind? Just sign in again before that date to cancel the deletion.

deletion-cancelled-subject = Account deletion cancelled
deletion-cancelled-body = You signed in again, so the deletion of your Encre account is cancelled and your data is kept.

export-ready-subject = Your Encre export is ready
export-ready-body = The archive of your data is ready to download. The link stays valid for { $days ->
        [one] { $days } day
       *[other] { $days } days
    }.
export-ready-action = Download the archive

org-invite-subject = Invitation to join { $org } on Encre
org-invite-body = You're invited to join “{ $org }” on Encre. Accept the invitation from the app.
org-invite-action = View the invitation

org-invite-reminder-subject = Reminder: invitation to join { $org }
org-invite-reminder-body = Your invitation to join “{ $org }” on Encre is still waiting.
org-invite-reminder-action = View the invitation

note-shared-subject = “{ $title }” was shared with you
note-shared-body = { $sender } gave you access to the note “{ $title }” on Encre.
note-shared-action = Open the note

note-invite-subject = Invitation to the note “{ $title }”
note-invite-body = { $sender } invites you to view the note “{ $title }”. Create your free Encre account to open it.
note-invite-action = Accept the invitation

mail-personal-message = Message from { $sender }:

mcp-consent-subject = An app is asking to access your notes
mcp-consent-body = An app is asking to read your Encre notes. Open the link to accept or decline. If you didn't start this, decline it.
mcp-consent-action = Review the request

school-export-ready-subject = Data export for { $student } is ready
school-export-ready-body = The archive of { $student }'s data, requested on behalf of your school, is ready. The link stays valid for { $days ->
        [one] { $days } day
       *[other] { $days } days
    }. Keep it according to your school's rules.
school-export-ready-action = Download the archive

school-export-notice-subject = Your school requested an export of your data
school-export-notice-body = { $org } requested a copy of your Encre account data, as its agreement with Encre allows. If you have questions, contact your school.

school-erasure-subject = Your Encre account will be deleted
school-erasure-body =
    { $org } requested the deletion of your Encre account. It will be permanently erased on { $date }.

    Remember to export or save anything you need before that date. If you have questions, contact your school.
