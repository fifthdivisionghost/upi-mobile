# Project context

A mobile UPI app for India, on Android and iOS, that is meant to go live for real payments. The current app runs entirely on fictional local data. All first-party logic, interface, styling and the backend are kept in Rust, apart from any native bridge that DECISIONS.md allows. A Rust backend, onboarding and device binding are now in scope, built against a sandbox. Real money stays out of scope until the partner bank and NPCI approve the app, as set out in ROADMAP.md. AI functionality is not in scope.

Track work in GitHub issues. Push verified commits to a feature branch and open a pull request linked to its issue. Keep the default branch for changes that land through pull requests.
After a pull request merges, delete its local and remote feature branch once it has no unmerged work and no open pull request depends on it.
