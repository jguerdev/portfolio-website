import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { AboutPage } from './AboutPage';
import type { Profile } from '@/api';

const { useProfileMock } = vi.hoisted(() => ({ useProfileMock: vi.fn() }));

vi.mock('@/hooks', () => ({
    useProfile: useProfileMock,
}));

function makeProfile(overrides: Partial<Profile> = {}): Profile {
    return {
        name: 'Javier Guerra',
        title: 'Software Engineer',
        email: 'guerrajavierswe@att.net',
        location: 'United States',
        bio: 'Modern C++ background.\n\nTransitioning to Rust for memory safety.',
        shortBio: 'Software engineer',
        skills: [],
        socialLinks: [],
        experience: [],
        education: [],
        ...overrides,
    };
}

function renderAbout() {
    return render(
        <MemoryRouter>
            <AboutPage />
        </MemoryRouter>,
    );
}

describe('AboutPage', () => {
    beforeEach(() => {
        useProfileMock.mockReset();
    });

    it('hides the Skills section and separators when skills, experience, and education are empty', () => {
        useProfileMock.mockReturnValue({
            data: makeProfile(),
            message: null,
            loading: false,
            error: null,
            refetch: vi.fn(),
        });

        const { container } = renderAbout();

        expect(
            screen.getByRole('heading', { level: 1, name: 'Javier Guerra' }),
        ).toBeInTheDocument();
        expect(screen.queryByText('Skills & Technologies')).not.toBeInTheDocument();
        expect(container.querySelectorAll('[data-orientation="horizontal"]')).toHaveLength(0);
    });

    it('renders populated skills cleanly with a single separator', () => {
        useProfileMock.mockReturnValue({
            data: makeProfile({
                skills: [{ category: 'Systems & Languages', items: ['C++', 'Rust'] }],
            }),
            message: null,
            loading: false,
            error: null,
            refetch: vi.fn(),
        });

        const { container } = renderAbout();

        expect(screen.getByRole('heading', { name: 'Skills & Technologies' })).toBeInTheDocument();
        expect(screen.getByText('Systems & Languages')).toBeInTheDocument();
        expect(screen.getByText('Rust')).toBeInTheDocument();
        expect(container.querySelectorAll('[data-orientation="horizontal"]')).toHaveLength(1);
    });

    it('renders work experience and education entries', () => {
        useProfileMock.mockReturnValue({
            data: makeProfile({
                experience: [
                    {
                        company: 'Example Shop',
                        position: 'Developer',
                        startDate: 'Nov 2025',
                        endDate: 'Feb 2026',
                        description: 'Built a web application.',
                        highlights: ['Added appointments.'],
                    },
                ],
                education: [
                    {
                        institution: 'Example University',
                        degree: 'Bachelor of Arts',
                        field: 'Computer Science',
                        startYear: '2026',
                        endYear: '2028',
                    },
                ],
            }),
            message: null,
            loading: false,
            error: null,
            refetch: vi.fn(),
        });

        renderAbout();

        expect(screen.getByRole('heading', { name: 'Work Experience' })).toBeInTheDocument();
        expect(screen.getByText('Example Shop')).toBeInTheDocument();
        expect(screen.getByText('Added appointments.')).toBeInTheDocument();
        expect(screen.getByRole('heading', { name: 'Education' })).toBeInTheDocument();
        expect(screen.getByText('Example University')).toBeInTheDocument();
        expect(screen.getByText(/Computer Science/)).toBeInTheDocument();
    });
});
